<?php

namespace App\Discography;

use App\Entity\DiscographyVersion;
use Symfony\Component\DependencyInjection\Attribute\Autowire;
use Symfony\Contracts\HttpClient\HttpClientInterface;

/**
 * Opens a pull request on the reference with GitHub's API, with no git:
 * one tree, one commit, one branch, one pull request.
 */
class GitHubProposals
{
    public function __construct(
        private readonly HttpClientInterface $githubClient,
        #[Autowire('%env(GITHUB_TOKEN)%')] private readonly string $token,
        #[Autowire('%env(REFERENCE_REPOSITORY)%')] private readonly string $reference,
        #[Autowire('%env(REFERENCE_BRANCH)%')] private readonly string $branch,
        #[Autowire('%env(REFERENCE_PROPOSE_FROM)%')] private readonly string $proposeFrom,
    ) {
    }

    public function isEnabled(): bool
    {
        return '' !== $this->token && 'none' !== $this->token;
    }

    /**
     * @param array<string, DiscographyVersion> $versions by slug
     *
     * @return array{number: int, url: string}
     */
    public function open(array $versions): array
    {
        $from = '' === $this->proposeFrom ? $this->reference : $this->proposeFrom;
        if ($from !== $this->reference) {
            // a fork: bring its branch up to the reference first
            $this->call('POST', \sprintf('/repos/%s/merge-upstream', $from), ['branch' => $this->branch]);
        }

        $base = $this->call('GET', \sprintf('/repos/%s/git/ref/heads/%s', $from, $this->branch))['object']['sha'];
        $baseTree = $this->call('GET', \sprintf('/repos/%s/git/commits/%s', $from, $base))['tree']['sha'];

        $tree = $this->call('POST', \sprintf('/repos/%s/git/trees', $from), [
            'base_tree' => $baseTree,
            'tree' => array_values(array_map(static fn (DiscographyVersion $v): array => [
                'path' => 'discography/'.$v->getSlug().'.toml',
                'mode' => '100644',
                'type' => 'blob',
                'content' => $v->getContent(),
            ], $versions)),
        ])['sha'];

        $count = \count($versions);
        $commit = $this->call('POST', \sprintf('/repos/%s/git/commits', $from), [
            'message' => \sprintf("Discographies from the service: %d files\n\nForkstify: discography service", $count),
            'tree' => $tree,
            'parents' => [$base],
        ])['sha'];

        $name = 'service/discographies-'.substr($commit, 0, 7);
        $this->call('POST', \sprintf('/repos/%s/git/refs', $from), ['ref' => 'refs/heads/'.$name, 'sha' => $commit]);

        $owner = strstr($from, '/', true);
        $pull = $this->call('POST', \sprintf('/repos/%s/pulls', $this->reference), [
            'title' => \sprintf('Discographies from the service (%d)', $count),
            'head' => $from === $this->reference ? $name : $owner.':'.$name,
            'base' => $this->branch,
            'body' => self::body($versions),
        ]);

        return ['number' => $pull['number'], 'url' => $pull['html_url']];
    }

    /** @return array{merged: bool, closed: bool} */
    public function state(int $number): array
    {
        $pull = $this->call('GET', \sprintf('/repos/%s/pulls/%d', $this->reference, $number));

        return ['merged' => (bool) ($pull['merged'] ?? false), 'closed' => 'closed' === ($pull['state'] ?? null)];
    }

    /** @param array<string, DiscographyVersion> $versions */
    private static function body(array $versions): string
    {
        $new = $changed = [];
        foreach ($versions as $slug => $version) {
            if (DiscographyVersion::PENDING === $version->getStatus()) {
                $changed[] = '- `'.$slug.'`';
            } else {
                $new[] = '- `'.$slug.'`';
            }
        }

        $body = "Discographies harvested from MusicBrainz by forkstify's listeners and gathered by the service (0041). Nothing in them says who sent them.\n";
        if ([] !== $new) {
            $body .= "\n**New or completed** — already shared on the service:\n\n".implode("\n", $new)."\n";
        }
        if ([] !== $changed) {
            $body .= "\n**Changed** — held on the service until this review (0044):\n\n".implode("\n", $changed)."\n";
        }

        return $body;
    }

    /** @param array<mixed>|null $json @return array<mixed> */
    private function call(string $method, string $path, ?array $json = null): array
    {
        $response = $this->githubClient->request($method, $path, null === $json ? [] : ['json' => $json]);

        return $response->toArray();
    }
}
