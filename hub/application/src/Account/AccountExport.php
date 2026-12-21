<?php

namespace App\Account;

use App\Entity\Account;
use App\Entity\DiscographyVersion;
use App\Entity\File;
use App\Entity\FileVersion;
use App\Repository\DeviceRepository;
use App\Repository\DiscographyVersionRepository;
use App\Repository\FileRepository;
use App\Repository\FileVersionRepository;
use Devium\Toml\Toml;
use Symfony\Component\HttpFoundation\BinaryFileResponse;
use Symfony\Component\HttpFoundation\ResponseHeaderBag;

/**
 * Everything the hub holds about an account, to read or to leave with
 * (0043): the catalog's files where a git catalog has them, so the zip
 * imports as one (0037); `account.toml`, the account, its machines and the
 * discographies it sent; `history/<revision>/<path>`, every version kept.
 */
final class AccountExport
{
    public function __construct(
        private readonly FileRepository $files,
        private readonly FileVersionRepository $versions,
        private readonly DeviceRepository $devices,
        private readonly DiscographyVersionRepository $discographies,
    ) {
    }

    public function response(Account $account): BinaryFileResponse
    {
        $path = $this->zip($account);
        $response = new BinaryFileResponse($path);
        $response->setContentDisposition(ResponseHeaderBag::DISPOSITION_ATTACHMENT, 'forkstify-'.(new \DateTimeImmutable())->format('Y-m-d').'.zip');
        $response->headers->set('Content-Type', 'application/zip');

        return $response->deleteFileAfterSend();
    }

    public function zip(Account $account): string
    {
        $path = tempnam(sys_get_temp_dir(), 'export');
        $zip = new \ZipArchive();
        if (true !== $zip->open($path, \ZipArchive::OVERWRITE)) {
            throw new \RuntimeException('Cannot write the export.');
        }

        foreach ($this->files->findBy(['account' => $account, 'deleted' => false], ['path' => 'ASC']) as $file) {
            \assert($file instanceof File);
            $zip->addFromString($file->getPath(), (string) $file->getContent());
        }

        $history = [];
        foreach ($this->versions->findBy(['account' => $account], ['revision' => 'ASC']) as $version) {
            \assert($version instanceof FileVersion);
            $entry = [
                'revision' => $version->getRevision(),
                'path' => $version->getPath(),
                'at' => $version->getCreatedAt()->format(\DATE_ATOM),
                'computer' => $version->getDevice()?->getName() ?? '(signed out)',
                'deleted' => null === $version->getContent(),
            ];
            if (null !== $version->getBasedOn()) {
                $entry['based_on'] = $version->getBasedOn();
            }
            $history[] = $entry;
            if (null !== $version->getContent()) {
                $zip->addFromString(\sprintf('history/%d/%s', $version->getRevision(), $version->getPath()), $version->getContent());
            }
        }

        $devices = [];
        foreach ($this->devices->findBy(['account' => $account], ['createdAt' => 'ASC']) as $device) {
            $devices[] = array_filter([
                'name' => $device->getName(),
                'platform' => $device->getPlatform(),
                'app_version' => $device->getAppVersion(),
                'signed_in' => $device->getCreatedAt()->format(\DATE_ATOM),
                'last_sync' => $device->getLastSyncAt()?->format(\DATE_ATOM),
                'signed_out' => $device->isRevoked(),
            ], static fn (mixed $value): bool => null !== $value);
        }

        $sent = array_map(static fn (DiscographyVersion $v): array => [
            'slug' => $v->getSlug(),
            'revision' => $v->getId(),
            'status' => $v->getStatus(),
        ], $this->discographies->findBy(['account' => $account], ['id' => 'ASC']));

        $zip->addFromString('account.toml', "# Everything the forkstify hub holds about this account.\n".Toml::encode(array_filter([
            'email' => $account->getEmail(),
            'email_confirmed' => null !== $account->getEmailVerifiedAt(),
            'created' => $account->getCreatedAt()->format(\DATE_ATOM),
            'last_seen' => $account->getLastSeenAt()?->format(\DATE_ATOM),
            'repository' => $account->getFork(),
            'computer' => $devices,
            'history' => $history,
            'discography_sent' => $sent,
        ], static fn (mixed $value): bool => null !== $value && [] !== $value)));

        $zip->close();

        return $path;
    }
}
