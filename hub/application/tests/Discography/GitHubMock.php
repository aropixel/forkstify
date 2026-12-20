<?php

namespace App\Tests\Discography;

use Symfony\Component\HttpClient\Response\MockResponse;

/** GitHub's API as the proposals use it, recording every call. */
final class GitHubMock
{
    /** @var list<array{method: string, url: string, body: array<mixed>}> */
    public array $calls = [];

    /** What GET /pulls/<n> answers. */
    public array $pull = ['state' => 'open', 'merged' => false];

    public function __invoke(string $method, string $url, array $options): MockResponse
    {
        $body = isset($options['body']) && '' !== $options['body'] ? json_decode($options['body'], true) : [];
        $this->calls[] = ['method' => $method, 'url' => $url, 'body' => $body ?? []];
        $path = (string) parse_url($url, \PHP_URL_PATH);

        $answer = match (true) {
            str_contains($path, '/git/ref/heads/') => ['object' => ['sha' => 'base0000']],
            str_contains($path, '/git/commits/') => ['tree' => ['sha' => 'tree0000']],
            str_ends_with($path, '/git/trees') => ['sha' => 'tree1111'],
            str_ends_with($path, '/git/commits') => ['sha' => 'abcdef1234567890'],
            str_ends_with($path, '/git/refs') => ['ref' => $body['ref'] ?? ''],
            str_ends_with($path, '/merge-upstream') => ['message' => 'ok'],
            'POST' === $method && str_ends_with($path, '/pulls') => ['number' => 7, 'html_url' => 'https://github.com/example/catalog/pull/7'],
            1 === preg_match('~/pulls/\d+$~', $path) => $this->pull,
            default => throw new \LogicException("Unexpected call: $method $url"),
        };

        return new MockResponse(json_encode($answer), ['http_code' => 'POST' === $method ? 201 : 200]);
    }

    /** @return list<array{method: string, url: string, body: array<mixed>}> */
    public function to(string $suffix): array
    {
        return array_values(array_filter($this->calls, static fn (array $c): bool => str_ends_with((string) parse_url($c['url'], \PHP_URL_PATH), $suffix)));
    }
}
