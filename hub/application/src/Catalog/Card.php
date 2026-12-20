<?php

namespace App\Catalog;

use Devium\Toml\Toml;

/**
 * An artist's card as the hub reads it (0007, 0010): what a profile shows
 * of it — name, identity, tags, origin, years — and its links.
 */
final class Card
{
    /**
     * @return array{name: string, mbid: ?string, tags: list<string>, origin: ?string, begin: ?string, end: ?string,
     *               links: list<array{to: string, type: string, note: ?string, proximity: ?int}>}|null null when unreadable
     */
    public static function parse(string $text): ?array
    {
        try {
            $data = Toml::decode($text, asArray: true);
        } catch (\Throwable) {
            return null;
        }
        if (!\is_array($data) || !\is_string($data['name'] ?? null)) {
            return null;
        }
        $links = [];
        foreach (\is_array($data['links'] ?? null) ? $data['links'] : [] as $link) {
            if (\is_array($link) && \is_string($link['to'] ?? null) && \is_string($link['type'] ?? null)) {
                $links[] = [
                    'to' => $link['to'],
                    'type' => $link['type'],
                    'note' => \is_string($link['note'] ?? null) ? $link['note'] : null,
                    'proximity' => \is_int($link['proximity'] ?? null) ? $link['proximity'] : null,
                ];
            }
        }
        $text = static fn (string $key): ?string => \is_scalar($data[$key] ?? null) ? (string) $data[$key] : null;

        return [
            'name' => $data['name'],
            'mbid' => $text('mbid'),
            'tags' => array_values(array_filter(\is_array($data['tags'] ?? null) ? $data['tags'] : [], \is_string(...))),
            'origin' => $text('origin'),
            'begin' => $text('begin'),
            'end' => $text('end'),
            'links' => $links,
        ];
    }
}
