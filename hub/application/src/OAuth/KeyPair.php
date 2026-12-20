<?php

namespace App\OAuth;

/**
 * The RSA key pair that signs the access tokens. Made once per machine,
 * kept out of the repository (config/jwt/*.pem is ignored by git).
 */
final class KeyPair
{
    /**
     * @return bool whether a new pair was written
     */
    public static function ensure(string $privatePath, string $publicPath): bool
    {
        if (is_file($privatePath) && is_file($publicPath)) {
            return false;
        }

        $key = openssl_pkey_new(['private_key_bits' => 2048, 'private_key_type' => \OPENSSL_KEYTYPE_RSA]);
        if (false === $key || !openssl_pkey_export($key, $private)) {
            throw new \RuntimeException('OpenSSL could not make the key pair.');
        }
        $details = openssl_pkey_get_details($key);
        if (false === $details) {
            throw new \RuntimeException('OpenSSL could not read the public key.');
        }

        $directory = \dirname($privatePath);
        if (!is_dir($directory) && !mkdir($directory, 0o700, true)) {
            throw new \RuntimeException(\sprintf('Cannot create "%s".', $directory));
        }
        file_put_contents($privatePath, $private);
        // league/oauth2-server refuses a private key readable by others
        chmod($privatePath, 0o600);
        file_put_contents($publicPath, $details['key']);

        return true;
    }
}
