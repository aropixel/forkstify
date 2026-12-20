<?php

namespace App\Tests;

use App\Command\OAuthClientCommand;
use Doctrine\ORM\EntityManagerInterface;
use Doctrine\ORM\Tools\SchemaTool;
use Symfony\Bundle\FrameworkBundle\KernelBrowser;
use Symfony\Bundle\FrameworkBundle\Test\WebTestCase;
use Symfony\Bundle\FrameworkBundle\Console\Application;
use Symfony\Component\Console\Tester\CommandTester;

abstract class HubTestCase extends WebTestCase
{
    protected KernelBrowser $client;

    protected function setUp(): void
    {
        $this->client = static::createClient();
        // the tokens and the session live across the requests of one test
        $this->client->disableReboot();

        $entities = static::getContainer()->get(EntityManagerInterface::class);
        $schema = new SchemaTool($entities);
        $schema->dropDatabase();
        $schema->createSchema($entities->getMetadataFactory()->getAllMetadata());

        $console = new Application(self::$kernel);
        (new CommandTester($console->find('app:oauth:keys')))->execute([]);
        (new CommandTester($console->find('app:oauth:client')))->execute([]);
    }

    /**
     * Signs up in the browser and goes through the app's PKCE flow.
     *
     * @return array{access_token: string, refresh_token: string}
     */
    protected function signUpAndAuthorize(string $email = 'listener@example.org', string $deviceName = 'Desk', bool $signUp = true): array
    {
        $verifier = bin2hex(random_bytes(32));
        $challenge = rtrim(strtr(base64_encode(hash('sha256', $verifier, true)), '+/', '-_'), '=');
        $redirect = 'http://127.0.0.1:53682/callback';

        $this->client->request('GET', '/oauth/authorize?'.http_build_query([
            'response_type' => 'code',
            'client_id' => OAuthClientCommand::IDENTIFIER,
            'redirect_uri' => $redirect,
            'scope' => 'sync',
            'state' => 'xyz',
            'code_challenge' => $challenge,
            'code_challenge_method' => 'S256',
            'device_name' => $deviceName,
            'platform' => 'linux',
            'app_version' => '0.9.0',
        ]));
        self::assertResponseRedirects('/sign-in');

        if ($signUp) {
            $this->client->request('GET', '/sign-up');
            $this->client->submitForm('create my account', ['name' => 'Listener', 'email' => $email, 'password' => 'a long enough password']);
        } else {
            $this->client->request('GET', '/sign-in');
            $this->client->submitForm('Sign in', ['email' => $email, 'password' => 'a long enough password']);
        }
        // back to the authorize request, which sends the code to the app
        $location = (string) $this->client->getResponse()->headers->get('Location');
        self::assertStringContainsString('/oauth/authorize', $location);
        $this->client->request('GET', $location);
        $callback = (string) $this->client->getResponse()->headers->get('Location');
        self::assertStringStartsWith($redirect, $callback);
        parse_str((string) parse_url($callback, \PHP_URL_QUERY), $query);
        self::assertSame('xyz', $query['state']);

        $this->client->request('POST', '/oauth/token', [
            'grant_type' => 'authorization_code',
            'client_id' => OAuthClientCommand::IDENTIFIER,
            'redirect_uri' => $redirect,
            'code' => $query['code'],
            'code_verifier' => $verifier,
        ]);
        self::assertResponseIsSuccessful();
        // the next sign-in in this browser starts afresh
        $this->client->getCookieJar()->clear();

        return json_decode((string) $this->client->getResponse()->getContent(), true, flags: \JSON_THROW_ON_ERROR);
    }

    /** @param array<mixed>|null $body */
    protected function api(string $method, string $uri, string $token, ?array $body = null, string $version = '0.9.0'): array
    {
        $this->client->request($method, $uri, server: [
            'HTTP_AUTHORIZATION' => 'Bearer '.$token,
            'HTTP_FORKSTIFY_VERSION' => $version,
            'CONTENT_TYPE' => 'application/json',
        ], content: null === $body ? null : json_encode($body, \JSON_THROW_ON_ERROR));
        $content = (string) $this->client->getResponse()->getContent();

        return json_validate($content) ? json_decode($content, true) : [];
    }
}
