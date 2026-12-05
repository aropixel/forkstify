<?php

namespace App\EventListener;

use App\Entity\Device;
use Doctrine\ORM\EntityManagerInterface;
use Psr\Clock\ClockInterface;
use Symfony\Bundle\SecurityBundle\Security;
use Symfony\Component\DependencyInjection\Attribute\Autowire;
use Symfony\Component\EventDispatcher\Attribute\AsEventListener;
use Symfony\Component\HttpFoundation\JsonResponse;
use Symfony\Component\HttpKernel\Event\ControllerEvent;
use Symfony\Component\HttpKernel\Event\ExceptionEvent;
use Symfony\Component\HttpKernel\Event\ResponseEvent;
use Symfony\Component\HttpKernel\Exception\HttpExceptionInterface;
use Symfony\Component\HttpKernel\KernelEvents;
use Symfony\Component\RateLimiter\RateLimiterFactoryInterface;

/**
 * The frame of the API (0040, 6): the app states its version in
 * `Forkstify-Version`, one too old gets 426; a device past its rate gets
 * 429 with Retry-After; errors are application/problem+json.
 */
final class ApiFrame
{
    public function __construct(
        private readonly Security $security,
        private readonly EntityManagerInterface $entities,
        private readonly ClockInterface $clock,
        #[Autowire('%env(MIN_APP_VERSION)%')] private readonly string $minimum,
        #[Autowire(service: 'limiter.sync')] private readonly RateLimiterFactoryInterface $limiter,
    ) {
    }

    #[AsEventListener(KernelEvents::CONTROLLER)]
    public function check(ControllerEvent $event): void
    {
        $request = $event->getRequest();
        $device = $this->security->getUser();
        if (!$event->isMainRequest() || !str_starts_with($request->getPathInfo(), '/v1/') || !$device instanceof Device) {
            return;
        }

        $version = (string) $request->headers->get('Forkstify-Version', '');
        if (1 !== preg_match('~\A\d+\.\d+\.\d+~', $version) || version_compare($version, $this->minimum, '<')) {
            $detail = \sprintf('This service needs forkstify %s or later.', $this->minimum);
            $event->setController(static fn () => self::problem(426, 'Update forkstify', $detail));

            return;
        }
        if ($device->getAppVersion() !== $version) {
            $device->setAppVersion($version);
        }
        // any call of a machine keeps its account alive (0043); written once a day at most
        $now = \DateTimeImmutable::createFromInterface($this->clock->now());
        $account = $device->getAccount();
        if (null === $account->getLastSeenAt() || $account->getLastSeenAt() < $now->modify('-1 day')) {
            $account->seen($now);
            $this->entities->flush();
        }

        $limit = $this->limiter->create($device->getUserIdentifier())->consume();
        if (!$limit->isAccepted()) {
            $retry = max(1, $limit->getRetryAfter()->getTimestamp() - time());
            $event->setController(static fn () => self::problem(429, 'Too many requests', 'Wait before syncing again.', ['Retry-After' => (string) $retry]));
        }
    }

    #[AsEventListener(KernelEvents::EXCEPTION)]
    public function problems(ExceptionEvent $event): void
    {
        if (!str_starts_with($event->getRequest()->getPathInfo(), '/v1/')) {
            return;
        }
        $error = $event->getThrowable();
        if ($error instanceof HttpExceptionInterface) {
            $event->setResponse(self::problem($error->getStatusCode(), null, $error->getMessage(), $error->getHeaders()));
        }
    }

    /** The firewall's refusals (no token, a token refused) come as text: the same shape for them. */
    #[AsEventListener(KernelEvents::RESPONSE)]
    public function refusals(ResponseEvent $event): void
    {
        $response = $event->getResponse();
        if (!$event->isMainRequest() || !str_starts_with($event->getRequest()->getPathInfo(), '/v1/')
            || $response->getStatusCode() < 400 || $response instanceof JsonResponse) {
            return;
        }
        $problem = self::problem($response->getStatusCode(), null, trim(strip_tags((string) $response->getContent())));
        $problem->headers->add(array_diff_key($response->headers->all(), ['content-type' => true]));
        $event->setResponse($problem);
    }

    /** @param array<string, string> $headers */
    private static function problem(int $status, ?string $title, string $detail, array $headers = []): JsonResponse
    {
        $body = ['type' => 'about:blank', 'title' => $title ?? (JsonResponse::$statusTexts[$status] ?? 'Error'), 'status' => $status, 'detail' => $detail];

        return new JsonResponse($body, $status, ['Content-Type' => 'application/problem+json'] + $headers);
    }
}
