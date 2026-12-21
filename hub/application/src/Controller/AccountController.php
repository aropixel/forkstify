<?php

namespace App\Controller;

use App\Account\AccountDeletion;
use App\Account\AccountExport;
use App\Account\Handle;
use App\Catalog\AccountCatalog;
use App\Catalog\Fork;
use App\Catalog\ForkUnreadable;
use App\Entity\Account;
use App\Entity\FormerHandle;
use App\Entity\HostedPatch;
use App\Repository\AccountRepository;
use App\Repository\DeviceRepository;
use App\Security\PasswordRule;
use Doctrine\ORM\EntityManagerInterface;
use Symfony\Bundle\FrameworkBundle\Controller\AbstractController;
use Symfony\Bundle\SecurityBundle\Security;
use Symfony\Component\HttpFoundation\RedirectResponse;
use Symfony\Component\HttpFoundation\Request;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\PasswordHasher\Hasher\UserPasswordHasherInterface;
use Symfony\Component\Routing\Attribute\Route;
use Symfony\Component\Security\Http\Attribute\CurrentUser;
use Symfony\Component\Validator\Validator\ValidatorInterface;

/**
 * My profile (H2, after the mockup "Website · my profile"): what visitors
 * see (0074), about me, my data — the sync, export, the password, deleting
 * (0043).
 */
final class AccountController extends AbstractController
{
    public const ABOUT_MAX = 140;
    public const NAME_MAX = 60;

    public function __construct(
        private readonly AccountCatalog $catalogs,
        private readonly EntityManagerInterface $entities,
    ) {
    }

    #[Route('/account', name: 'account', methods: ['GET'])]
    public function show(#[CurrentUser] Account $account, DeviceRepository $devices): Response
    {
        return $this->page($account, $devices);
    }

    #[Route('/account/visibility', name: 'account_visibility', methods: ['POST'])]
    public function visibility(Request $request, #[CurrentUser] Account $account, EntityManagerInterface $entities): RedirectResponse
    {
        if (!$this->isCsrfTokenValid('account_visibility', (string) $request->request->get('_csrf_token'))) {
            $this->addFlash('error', 'The form expired. Try again.');

            return $this->redirectToRoute('account');
        }
        $account->publish($request->request->getBoolean('public'));
        $account->showParts(array_map(boolval(...), $request->request->all('parts')));
        $entities->flush();
        $this->addFlash('notice', $account->isPublic() ? 'Saved. Your page is public.' : 'Saved. Your page is private.');

        return $this->redirect($this->generateUrl('account').'#visitors');
    }

    #[Route('/account/about', name: 'account_about', methods: ['POST'])]
    public function about(
        Request $request,
        #[CurrentUser] Account $account,
        AccountRepository $accounts,
        EntityManagerInterface $entities,
        DeviceRepository $devices,
    ): Response {
        $form = [
            'name' => trim((string) $request->request->get('name', '')),
            'handle' => mb_strtolower(trim((string) $request->request->get('handle', ''))),
            'about' => trim((string) $request->request->get('about', '')),
        ];
        $errors = [];
        if (!$this->isCsrfTokenValid('account_about', (string) $request->request->get('_csrf_token'))) {
            $errors[] = 'The form expired. Try again.';
        } else {
            if ('' === $form['name']) {
                $errors[] = 'Give the name to show.';
            } elseif (mb_strlen($form['name']) > self::NAME_MAX) {
                $errors[] = 'A name has 60 characters at most.';
            }
            if (mb_strlen($form['about']) > self::ABOUT_MAX) {
                $errors[] = 'A few words: 140 characters at most.';
            }
            if ($form['handle'] !== $account->getHandle()) {
                if (null !== $problem = Handle::problem($form['handle'])) {
                    $errors[] = $problem;
                } elseif ($accounts->handleTaken($form['handle'], $account)) {
                    $errors[] = 'This handle is taken. Choose another.';
                }
            }
        }
        if ([] !== $errors) {
            return $this->page($account, $devices, $form, $errors, 422);
        }

        if ($form['handle'] !== $account->getHandle()) {
            $now = new \DateTimeImmutable();
            // taking back a handle left before: it is no longer a former one
            if (null !== $back = $entities->find(FormerHandle::class, $form['handle'])) {
                $entities->remove($back);
                $entities->flush();
            }
            // the old address keeps leading here for a year (0079, 4)
            $old = $entities->find(FormerHandle::class, $account->getHandle());
            if (null !== $old) {
                $entities->remove($old);
                $entities->flush();
            }
            $entities->persist(new FormerHandle($account->getHandle(), $account, $now));
            $account->changeHandle($form['handle']);
        }
        $account->rename($form['name']);
        $account->describe($form['about']);
        $entities->flush();
        $this->addFlash('notice', 'Saved.');

        return $this->redirect($this->generateUrl('account').'#about');
    }

    #[Route('/account/password', name: 'account_password', methods: ['GET', 'POST'])]
    public function password(
        Request $request,
        #[CurrentUser] Account $account,
        UserPasswordHasherInterface $hasher,
        ValidatorInterface $validator,
        EntityManagerInterface $entities,
    ): Response {
        $errors = [];
        if ($request->isMethod('POST')) {
            if (!$this->isCsrfTokenValid('account_password', (string) $request->request->get('_csrf_token'))) {
                $errors[] = 'The form expired. Try again.';
            } elseif (!$hasher->isPasswordValid($account, (string) $request->request->get('current', ''))) {
                $errors[] = 'This is not your password.';
            } else {
                $password = (string) $request->request->get('password', '');
                foreach ($validator->validate($password, PasswordRule::constraints()) as $violation) {
                    $errors[] = (string) $violation->getMessage();
                }
                if ([] === $errors) {
                    $account->setPassword($hasher->hashPassword($account, $password));
                    $entities->flush();
                    $this->addFlash('notice', 'Your password is changed.');

                    return $this->redirect($this->generateUrl('account').'#data');
                }
            }
        }

        return $this->render('pages/account_password.html.twig', ['errors' => $errors], new Response(status: [] === $errors ? 200 : 422));
    }

    #[Route('/account/export', name: 'account_export', methods: ['GET'])]
    public function export(#[CurrentUser] Account $account, AccountExport $export): Response
    {
        return $export->response($account);
    }

    #[Route('/account/delete', name: 'account_delete', methods: ['GET', 'POST'])]
    public function delete(
        Request $request,
        #[CurrentUser] Account $account,
        UserPasswordHasherInterface $hasher,
        AccountDeletion $deletion,
        Security $security,
    ): Response {
        $error = null;
        if ($request->isMethod('POST')) {
            if (!$this->isCsrfTokenValid('account_delete', (string) $request->request->get('_csrf_token'))) {
                $error = 'The form expired. Try again.';
            } elseif (!$hasher->isPasswordValid($account, (string) $request->request->get('password', ''))) {
                $error = 'This is not your password.';
            } else {
                $security->logout(false);
                $deletion->delete($account);

                return $this->render('pages/message.html.twig', [
                    'title' => 'Account deleted',
                    'message' => 'Your catalog, your listening, its history and your computers are gone from the hub. The backups follow within 30 days. Your computers keep their own copy.',
                ]);
            }
        }

        return $this->render('pages/account_delete.html.twig', ['error' => $error], new Response(status: null === $error ? 200 : 422));
    }

    /**
     * A light account's repository (0076, 1): pasted, read at once, and
     * from then on the profile's source; emptied, the account's synced
     * files are again.
     */
    #[Route('/account/repository', name: 'account_repository', methods: ['POST'])]
    public function repository(Request $request, #[CurrentUser] Account $account, Fork $fork): RedirectResponse
    {
        if (!$this->isCsrfTokenValid('account_repository', (string) $request->request->get('_csrf_token'))) {
            $this->addFlash('error', 'The form expired. Try again.');

            return $this->redirectToRoute('account', ['_fragment' => 'repository']);
        }
        $pasted = trim((string) $request->request->get('repository'));
        if ('' === $pasted || $request->request->has('stop')) {
            $fork->forget($account);
            $account->followFork(null);
            $this->entities->flush();
            $this->addFlash('notice', 'Your profile is no longer read from a repository.');

            return $this->redirectToRoute('account', ['_fragment' => 'repository']);
        }
        if (null === $address = Fork::address($pasted)) {
            $this->addFlash('error', 'Paste the address of a public repository on GitHub, GitLab or Codeberg, as https://github.com/you/catalog.');

            return $this->redirectToRoute('account', ['_fragment' => 'repository']);
        }
        if ($address !== $account->getFork()) {
            $fork->forget($account);
            $account->followFork($address);
        }
        try {
            $fork->read($account);
            $this->addFlash('notice', 'Read. Your profile shows what the repository holds, and is read again every day.');
        } catch (ForkUnreadable $problem) {
            $this->addFlash('error', $problem->getMessage());
        }
        $this->entities->flush();

        return $this->redirectToRoute('account', ['_fragment' => 'repository']);
    }

    /**
     * @param array{name: string, handle: string, about: string}|null $form what was typed, when refused
     * @param list<string>                                             $errors
     */
    private function page(Account $account, DeviceRepository $devices, ?array $form = null, array $errors = [], int $status = 200): Response
    {
        return $this->render('pages/account.html.twig', [
            'form' => $form ?? ['name' => $account->getName(), 'handle' => $account->getHandle(), 'about' => $account->getAbout()],
            'errors' => $errors,
            'parts' => array_keys(Account::PARTS),
            'last' => $devices->lastSynced($account),
            'about_max' => self::ABOUT_MAX,
            'counts' => $this->catalogs->of($account)->counts(),
            'patches' => $this->entities->getRepository(HostedPatch::class)->findBy(['account' => $account], ['createdAt' => 'DESC']),
        ], new Response(status: $status));
    }
}
