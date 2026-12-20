<?php

namespace App\Twig;

use Symfony\Component\DependencyInjection\Attribute\Autowire;
use Twig\Attribute\AsTwigFunction;

/** A file Vite built in public/build (the map, H4): its address, versioned; null when not built. */
final class Build
{
    public function __construct(#[Autowire('%kernel.project_dir%/public')] private readonly string $public)
    {
    }

    #[AsTwigFunction('build')]
    public function build(string $file): ?string
    {
        $path = $this->public.'/build/'.$file;

        return is_file($path) ? '/build/'.$file.'?v='.filemtime($path) : null;
    }
}
