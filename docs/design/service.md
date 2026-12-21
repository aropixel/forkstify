# The hub

Working note, opened on 2026-12-05 from a conversation between Joel and
the agent. **Decided** = Joel's call, recorded in
[0038](../decisions/0038-the-service-symfony-in-the-repository.md);
**direction** = proposed, uncontradicted; **to settle** = open.

The hub is the second catalog store of
[0037](../decisions/0037-two-catalog-stores-git-or-the-service.md): for
whoever does not want git, an account that keeps their catalog and syncs
their machines. Its principle comes from
[desktop-app-and-website.md](desktop-app-and-website.md): **the server
stores and shows, the client computes** — and it never calls Spotify's
API.

## Why now

Joel, 2026-12-05: the hub is integrated **now**, alongside the
getting-started path, rather than after the name and the website as the
earlier sequence said. No website for the time being: the app is the only
client.

## Decided

- **In this repository**, under `hub/` — one commit changes the API
  and its client in the core; the decisions and the licence are shared.
  It has its own container and its own deployment, as `app/` has its own
  build. Splitting it out later stays possible without losing history.
- **PHP and Symfony** — **8.2** since [0039](../decisions/0039-the-service-on-symfony-8-2.md), not the LTS — Doctrine, **MySQL**; JSON over
  HTTP; the contract described once in an OpenAPI file in `hub/`,
  which the core's client follows.
- **Hosted on hosting Joel already has**, under a domain he already
  holds — no domain to
  buy before the name is settled. **The hub's address is a setting of
  the app**, so moving it later breaks no installation.
- **The stack** (Joel, 2026-12-05): **PHP 8.4**, started from **JoliCode's
  docker-starter** (the containers and the `castor` tasks for working on
  it), with **a deployment stack inside it, Castor and Ansible**. Joel sets
  it up. *Since [0081](../decisions/0081-the-hub-runs-on-mariadb.md)
  (2026-12-21): MariaDB 10.11, and our deployment a copy by `rsync`, no
  Ansible.*
- **Version 1**: accounts; the cards I added or changed; the learned
  layer synced between machines; the discographies, shared. Later:
  patches, public pages, proposing to the reference from the hub.
- **Signing in through the browser**, as Spotify's: the app opens the
  hub's sign-in or sign-up page and gets a token back on a local
  callback (PKCE) — no password typed into the app. The hub's only
  pages: sign in, sign up, privacy, deleting one's account. **Emails
  through Mailjet** (Joel's account): checking the address, a forgotten
  password.
- **The reference catalog comes from GitHub**, as an archive, with no
  git: the hub keeps no copy of it.
- **The same TOML on the machine in both stores**; only the sync differs
  — git on one side, HTTP on the other. The hub store works offline,
  with a queue of what is still to send.
- **Conflicts**: a card changed on two machines is a conflict, shown, not
  merged field by field (to begin with). The learned counters add up:
  they cannot conflict.
- **The discographies are shared** on the hub: once harvested by
  anyone, every account gets them — no MusicBrainz call nor work done
  twice. They are MusicBrainz data only
  ([0027](../decisions/0027-the-discography-is-catalog-material.md)); the
  match with Spotify stays on each machine
  ([0028](../decisions/0028-the-discography-file-and-its-match.md)), so
  sharing them stores no Spotify Content.

## The code is public — so that anyone can host one

**Decided** (Joel, 2026-12-05, after weighing a private repository): the
hub stays public, in this repository, as 0038 says — **so that anyone
can take the code and host their own hub, keeping their data in their
own hands.** The hub account is there to make forkstify easier to
use, not to own anyone's catalog. It joins the git store of 0037: two
ways to keep one's hand on one's data, one with git, one with a hub
of one's own.

What it asks of the hub and the app (**direction**):

- **Nothing specific to our hosting in the code**: every address, key
  and setting comes from the environment; the defaults name no host of
  ours.
- **Hostable by someone who is not us**: the docker-starter's containers,
  its production images, and a `hub/README.md` that walks through
  hosting one — database, Mailjet or any mailer Symfony knows, HTTPS,
  backups.
- **Decided** (Joel, 2026-12-05): **our deployment stack stays private** —
  the Ansible playbooks, the inventory, the vault, the Castor tasks that
  deploy, in a private repository of Joel's. It is operations, not the
  product: what someone needs to host their own hub is the code, its
  images and the README, not the way we run ours. Joel's habit, for the
  record: Ansible where he runs the server himself, a CI on a managed
  platform.
- **The app can point at any hub**: at the catalog step, "the
  forkstify hub" by default, and "another hub" with its address.
- **The MIT licence fits the goal**: anyone may run it, change it, even
  without giving their changes back. The AGPL would oblige a public
  hub's changes to be published (Mastodon's choice); not asked for —
  the goal is not to hold on to anything.

The repository being open source, the hub's code is public with it. That is not a
weakness in itself — Mastodon, Nextcloud, Symfony itself are public and
hosted everywhere: a hub's security must never rest on its code being
hidden. What public code changes is that a mistake is easier to find, so:

- **No secret in the repository**, ever: database password, Mailjet keys,
  the signing key of the tokens, `APP_SECRET` — in environment variables
  or a `.env.local` ignored by git, on the server only. Symfony's
  `secrets:` vault, if used, keeps its decryption key off the repository.
- **No infrastructure detail** either: the server's address, its users, its
  paths, the deployment's credentials stay out of the repository.
- **The usual guards**, which matter more than hiding: Symfony's security
  component for authentication and access (each account sees only its own
  rows), rate limiting on sign-in, sign-up and uploads, sizes and formats
  checked on everything received, HTTPS only, dependencies kept up to date
  (`composer audit` in the CI, Dependabot), backups of the database.
- **A way to report a flaw** privately: a `SECURITY.md` and GitHub's
  private vulnerability reporting.

## The account's pages stay on the hub's domain

**Decided** (Joel, 2026-12-20,
[0077](../decisions/0077-the-showcase-and-the-service-apart.md)): the
showcase (home, descriptive pages, download) is a private static site on
the main domain; the hub, open source, keeps every account page —
sign up, sign in, the owner's page, public profiles, patches, privacy,
terms — on its own subdomain, beside the API and OAuth. The session lives
there only. `/@name` on the main domain redirects to the hub. This
replaces the direction of 2026-12-05, which served the account's pages
under the website's domain from the same application.

## The shared discographies: trust

A discography sent by one account reaches all of them, so the hub
cannot take it on faith — a broken or malicious client could poison
everyone's. **Direction**:

- every file is checked on arrival: the format, the size, MBIDs that look
  like MBIDs, no field the format does not have;
- the hub keeps who sent each version, and a version can be thrown
  out with everything that account sent;
- what the hub already has is kept unless the new version only adds
  (new releases appended, as 0027 does), or the hub checks the change
  against MusicBrainz itself — which it otherwise never calls. **To
  settle**.

## To settle

- ~~How a discography's change is accepted~~ — settled by
  [0044](../decisions/0044-how-the-service-accepts-a-discography.md):
  checked on arrival, accepted when new or a pure addition, otherwise
  `pending` until the reference's review; a reference file changed in the
  reference comes into force.
- Between two hubs — ours and someone's own — whether
  discographies can be exchanged, or each hub keeps its own.
- ~~The shape of the API~~ — settled by
  [0040](../decisions/0040-the-service-api-syncs-files.md): files with a
  revision, two calls (`GET`/`POST /v1/changes`), the merge in the app
  with `merge-learned`, an account per profile, a token per machine,
  OAuth 2 with PKCE, discographies read with an account only.
- ~~Giving back to the reference~~ — settled by
  [0041](../decisions/0041-the-reference-is-the-top-of-the-pyramid.md):
  the reference is the top; the hub follows it down and opens a pull
  request every 50 files up; the reference wins; discographies only in
  v1.
- ~~The tables~~ — settled by
  [0042](../decisions/0042-the-service-tables.md): `account`, `device`,
  OAuth's from `league/oauth2-server-bundle`, `file` and its history
  `file_version` (from v1), `discography_version`, `discography`,
  `proposal`, `reference_state`.
- The history's retention, once real volumes are measured.
- Deleting an account: what goes (everything personal), what stays (the
  discographies it shared, which are MusicBrainz's).
- **Done** (2026-12-05): the docker-starter fetched into `hub/`,
  named `forkstify`, served locally on **its own subdomain,
  `https://hub.forkstify.local`** — the main domain is kept for the
  website (Joel). Three labels matter: with Avahi, nss-mdns sends a
  two-label `.local` name to mDNS only, never to `/etc/hosts`, and leaves
  longer ones alone (checked with `getent` on Joel's machine) — PHP 8.4, **MySQL
  8.4** in place of its PostgreSQL (`castor mysql` instead of `castor pg`),
  the starter's own README, changelog and CI removed, its licence kept as
  `LICENSE.docker-starter`. **Symfony 8.2 installed** (the skeleton,
  with its `AGENTS.md`); `castor start` brings the stack up, the
  welcome page answers on `https://hub.forkstify.local`, MySQL
  8.4.13 runs.
- **Done** (2026-12-05, branch `hub`): the first slice of the
  hub's own code — accounts (sign-up with the CC0 consent, sign-in,
  the privacy page of 0043 with the operator from the configuration),
  OAuth 2 with PKCE through `league/oauth2-server-bundle` (the app a
  public client, `forkstify-app`, redirected to a loopback address; the
  tokens issued to a `device`, so signing one machine out revokes its
  tokens only), the sync (`GET`/`POST /v1/changes`, every write kept in
  `file_version`), `GET`/`DELETE /v1/me`, `DELETE /v1/me/devices/{id}`,
  the frame (`Forkstify-Version` and 426, 429 per device, errors as
  `application/problem+json`), the contract in `hub/openapi.yaml`,
  12 end-to-end tests (`castor test`). Then the **emails**: a signed link
  to check the address at sign-up (sent again from the account page),
  a forgotten password through `symfonycasts/reset-password-bundle` (one
  answer whether the address has an account or not, a link that works
  once for an hour, which also confirms the address); Mailjet through
  `MAILER_DSN`, **Mailpit** in the development stack
  (`https://mail.hub.forkstify.local`, Joel); 16 tests. An
  unconfirmed address blocks nothing, and a new password signs no
  machine out (Joel, 2026-12-05). Then the **shared discographies** of
  [0044](../decisions/0044-how-the-service-accepts-a-discography.md):
  the file checked (all 429 of Joel's pass), the rule (new or a pure
  addition in force, anything else `pending`), `GET`/`PUT
  /v1/discographies`, and `app:reference:pull`, which follows the
  reference down (its 427 files taken in 10 s); 42 tests. Then the
  account's life (0043): any call of a machine keeps the account alive;
  `app:accounts:inactive`, daily, warns at eleven months and deletes a
  month after the warning; the export (`GET /v1/me/export` and the
  account page), a zip of the catalog's files at their paths, their
  history and `account.toml`; the page that deletes the account,
  behind the password; 46 tests. Then **the pull request up** (0041, 2):
  `app:reference:propose` gathers the versions sent by accounts, in force
  or `pending`, never proposed, not in the reference — the latest per
  artist — and once there are 50, opens one pull request through GitHub's
  API (a tree, a commit with the trailer `Forkstify: discography
  hub`, a branch `hub/discographies-<commit>`), with no word of
  who sent them; 51 tests. **Direction**, chosen while coding: **one pull
  request open at a time** — the next waits for it; a pull request
  **closed unmerged rejects** what it held as `pending`, and what was in
  force stays in force on the hub, never proposed again; a merged
  one comes down through `app:reference:pull`; a token with *Contents*
  and *Pull requests* in write, `none` proposing nothing, and
  `REFERENCE_PROPOSE_FROM` to push from a fork for a hub that cannot
  write to the reference.
- **The core's client** — settled by
  [0045](../decisions/0045-the-service-store-in-the-core.md), first slice
  done (2026-12-05): `store.rs`, `core/src/hub/`, `forkstify hub
  sign-in|join|sync|status|sign-out`. **Direction**, chosen while
  coding: a round's own writes come back through the feed and are
  recognized as the ancestor, not as a change; the local stack serves
  plain HTTP beside HTTPS (PHP's `HTTPS` follows `X-Forwarded-Proto`,
  `on` by default). **To settle** with slice 3: how a card changed on
  both sides is shown and settled.
- A CI for the hub, at the repository's root (its workflows only run
  from there), when there are tests to run.
- The privacy page's text (the learned layer is listening history:
  personal data under the GDPR) — settled by
  [0043](../decisions/0043-the-service-privacy.md), the text in
  [service-privacy.md](service-privacy.md). Still owed outside the code:
  the record of processing, the processing agreements, the legal notice.


## The plan for the hub's pages and the showcase (2026-12-20)

**Direction** (Joel, 2026-12-20; means settled by
[0079](../decisions/0079-building-the-hub-pages-and-the-showcase.md)).

The hub, in `hub/`:

- **H0 · the frame** — **done** (2026-12-20) — the Signal stylesheet copied from the app's
  tokens, the layout (header with the showcase's links, FR | EN, sign in
  or my avatar; footer: privacy, terms, source code, contact), the
  translator (English source, French), a neutral home, the terms page
  with the CC0 line.
- **H1 · accounts** — **done** (2026-12-20), but for the sign-in link — sign up (name, handle, 12 characters, "make my
  profile public", the CC0 line), sign in and forgotten password in
  Signal; `Account` gains handle, name, a few words, public, the
  switches. A sign-in link by email later.
- **H2 · my profile** — **done** (2026-12-20); a handle left stays the account's a year (direction: 0079 said "a while"), the counts of the mockup's head wait for H3 — replaces `/account`: the switches (0074), about
  me, my data (the sync and the last computer, export, change password,
  delete).
- **H3 · reading a catalog** — **done** (2026-12-20); the hub knows the plays, not the Spotify library (0030), and uses the default tuning — the reference's cards on the hub, the
  account's layer over them, familiarity in PHP.
- **H4 · the public profile** — **done** (2026-12-21) but for the patches published (H5) and "pick from the catalog" (H5) — `/@handle`: header, counts, tags, links,
  patches published, the catalog as a list, the Svelte map; its private
  states.
- **H5 · hosted patches** (0075) — **done** (2026-12-21); direction: an unpublished patch answers at a private address carrying a key, so its owner can open it in the app before publishing (0075 said both "private until published" and "its address to copy"); a new version (editing) waits — storage and address, look inside,
  pick (three columns, a to z), publish.
- **H6 · git users' profiles** (0076) — **done** (2026-12-21): any
  account may paste a public repository's address in "my profile";
  while it is there, the profile, the map and picking are drawn from it
  instead of the synced files. Direction: read as the forge's archive of
  the default branch (`HEAD`), with no git — GitHub, GitLab and
  Codeberg, whose archives need no credentials; another forge or a
  server of one's own waits for someone asking. The catalog files
  (`cards/`, `learned/artists/`, `learned/patches/`) kept in
  `var/forks/`, the cards the reference has word for word left out (a
  fork carries every card); read at once, then daily by
  `app:forks:read`; a repository that moved counts as a sign of life
  for the inactivity rule (0043), the last read kept when one fails.

The showcase, in its own private repository (Astro):

- **S1** the skeleton (layout, `/` and `/fr/`, the stylesheet from the
  hub) — **done** (2026-12-21), in the private repository
  `forkstify-website`: Astro 7, `bin/npm` in a container; the Signal
  files copied at build from the forkstify checkout beside it, or from
  the hub's `/signal/`; its links to the hub go through `/language/<code>?back=`
  so the hub opens in the same language — two addresses of the hub the
  showcase now relies on; **S2** the home after the mockup "Website · home" (its seven
  sections, how to start with the latest release, the account block
  leading to the hub) — **done** (2026-12-21): the release read from
  GitHub's API when the site is built (version, date, systems from the
  archives' names), a plainer sentence when it does not answer; the
  engine numbers shown are the defaults of docs/tuning.md; the French
  already in the app's words (S4's half for the home);
  **S3** the other pages (what it does, how it starts,
  download) — **done** (2026-12-21): *what it does* and *how it starts*
  stay sections of the home, the anchors the hub's header already links
  to; the download page reads the release at build and says what it
  carries — today forkstify in a terminal, the desktop app in no
  release yet —, with the plugin, the Arch package and the source;
  **S4** the words, French aligned on the app's (choix, patchs,
  decimal comma) and English — **done** (2026-12-21): both read
  through against the app, the tuning defaults, the setup and the
  README; the home's first step says *download forkstify* while the
  desktop app is in no release; a words check in the build; **S5** online, with
  `/@handle` redirected.

Order: H0 → S1, S2 alongside H1, H2 → H3, H4 → H5 → S3–S5 → H6.
