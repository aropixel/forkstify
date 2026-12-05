# forkstify — the service

The optional account behind forkstify's second catalog store
([0037](../docs/decisions/0037-two-catalog-stores-git-or-the-service.md),
[0038](../docs/decisions/0038-the-service-symfony-in-the-repository.md)):
it keeps a catalog and syncs a listener's machines, so that nobody needs
git. Anyone may host their own; the design and what is left to settle are
in [docs/design/service.md](../docs/design/service.md).

Built on JoliCode's [docker-starter](https://github.com/jolicode/docker-starter)
(MIT, see `LICENSE.docker-starter`): Symfony 8.2, PHP 8.4, MySQL 8.4, Traefik, driven
by [Castor](https://castor.jolicode.com). Every command below runs from
this `service/` directory.

## Running the application locally

### Requirements

A Docker environment is provided and requires you to have these tools available:

 * Docker
 * Bash
 * [Castor](https://github.com/jolicode/castor#installation)

#### Castor

Once `castor` is installed, in order to improve your usage of `castor` scripts, you
can install console autocompletion script.

If you are using bash:

```bash
castor completion | sudo tee /etc/bash_completion.d/castor
```

If you are using something else, please refer to your shell documentation. You
may need to use `castor completion > /to/somewhere`.

`castor` supports completion for `bash`, `zsh` & `fish` shells.

### Docker environment

The Docker infrastructure provides a web stack with:
 - NGINX
 - MySQL
 - PHP
 - Traefik
 - A container with some tooling:
   - Composer
   - Node
   - Yarn / NPM

### Domain configuration (first time only)

Before running the application for the first time, ensure your domain names
point the IP of your Docker daemon by editing your `/etc/hosts` file.

This IP is probably `127.0.0.1` unless you run Docker in a special VM (like docker-machine for example).

> [!NOTE]
> The router binds port 80 and 443, that's why it will work with `127.0.0.1`

```
echo '127.0.0.1 service.forkstify.local mail.service.forkstify.local' | sudo tee -a /etc/hosts
```

> [!NOTE]
> On a Linux with Avahi (`mdns_minimal [NOTFOUND=return]` in
> `/etc/nsswitch.conf`), a two-label name such as `forkstify.local` is
> asked of mDNS only and `/etc/hosts` is never read for it. A name of
> three labels or more, as this one, is left to `/etc/hosts` (nss-mdns
> 0.15's default): keep the service on a subdomain.

### Starting the stack

Launch the stack by running this command:

```bash
castor start
```

> [!NOTE]
> the first start of the stack should take a few minutes.

The site is now accessible at the hostnames you have configured over HTTPS
(you may need to accept self-signed SSL certificate if you do not have `mkcert`
installed on your computer - see below), and over plain HTTP too: the app
talks to the local service at `http://service.forkstify.local`, which it
accepts for a development address only
([0045](../docs/decisions/0045-the-service-store-in-the-core.md)).

To try the app against it, with a profile of its own:

```bash
forkstify --profile try service sign-in http://service.forkstify.local
```

`castor start` also migrates the database, makes the key pair that signs
the OAuth tokens (`application/config/jwt/`, ignored by git) and creates
the app's OAuth client, `forkstify-app`.

### What the service answers

- The pages, in the browser: `/sign-in`, `/sign-up`, `/forgot-password`,
  `/privacy`, `/account` (the data to download, the account to delete); the links of the emails, `/verify-email` and
  `/reset-password`.
- OAuth 2 with PKCE: `/oauth/authorize`, `/oauth/token`.
- The API under `/v1`, described in [`openapi.yaml`](openapi.yaml):
  `GET`/`POST /v1/changes` (the sync), `GET /v1/discographies` and
  `PUT /v1/discographies/{slug}` (the shared discographies),
  `GET`/`DELETE /v1/me`, `GET /v1/me/export`, `DELETE /v1/me/devices/{id}`.

### Scheduled tasks

A hosted service runs two commands on a schedule:

| Command | When | What |
|---|---|---|
| `bin/console app:reference:pull` | every hour | takes in the reference catalog's discographies when it moved |
| `bin/console app:reference:propose` | every hour, after the pull | opens a pull request on the reference once 50 discographies wait, one open at a time (0041) |
| `bin/console app:accounts:inactive` | once a day | warns the accounts no computer has synced for eleven months, deletes those warned a month ago and still left alone (0043) |

### Following the reference catalog

```bash
castor builder -- bin/console app:reference:pull
```

takes in the reference's discographies when it moved (one call to
GitHub otherwise). A hosted service runs it on a schedule, every hour
for instance.

### Emails

In development every email lands in [Mailpit](https://mailpit.axllent.org),
whose inbox is at `https://mail.service.forkstify.local`; none leaves the
machine. The tests send none (`null://null`) and check them with
Symfony's mailer assertions.

### Tests

```bash
castor test
```

They run on their own database, `app_test`.

### Settings

From the environment (`application/.env` holds the development values;
a hosted service sets its own, never in the repository):

| Variable | What |
|---|---|
| `APP_SECRET` | Symfony's secret |
| `DATABASE_URL` | the MySQL database |
| `OAUTH_ENCRYPTION_KEY` | encrypts the authorization codes and refresh tokens |
| `OAUTH_PRIVATE_KEY`, `OAUTH_PUBLIC_KEY`, `OAUTH_PASSPHRASE` | the key pair that signs the access tokens |
| `MAILER_DSN` | where the emails go: Mailpit in development, `mailjet+api://PUBLIC_KEY:PRIVATE_KEY@default` for Mailjet, or any transport Symfony knows |
| `MAILER_FROM` | the address the emails come from (with Mailjet, a sender it has validated) |
| `REFERENCE_REPOSITORY`, `REFERENCE_BRANCH` | the reference catalog the service follows, on GitHub |
| `GITHUB_TOKEN` | a token that may push a branch and open a pull request: fine-grained, *Contents* and *Pull requests* in read and write, on the reference or on your fork of it; `none` proposes nothing |
| `REFERENCE_PROPOSE_FROM` | empty to push the branches to the reference itself, or `you/forkstify-catalog`, a fork, if you cannot write to the reference |
| `MIN_APP_VERSION` | an app older than this gets 426 |
| `SERVICE_OPERATOR`, `SERVICE_CONTACT` | who runs the service, named on its privacy page (0043) |

### SSL certificates

HTTPS is supported out of the box. SSL certificates are not versioned and will
be generated the first time you start the infrastructure (`castor start`) or if
you run `castor docker:generate-certificates`.

If you have `mkcert` installed on your computer, it will be used to generate
locally trusted certificates. See [`mkcert` documentation](https://github.com/FiloSottile/mkcert#installation)
to understand how to install it. Do not forget to install CA root from `mkcert`
by running `mkcert -install`.

If you don't have `mkcert`, then self-signed certificates will instead be
generated with `openssl`. You can configure [infrastructure/docker/services/router/openssl.cnf](infrastructure/docker/services/router/openssl.cnf)
to tweak certificates.

You can run `castor docker:generate-certificates --force` to recreate new certificates
if some were already generated. Remember to restart the infrastructure to make
use of the new certificates with `castor build && castor up` or `castor start`.

### Git worktree support

This stack supports [git worktrees](https://git-scm.com/docs/git-worktree)
out of the box. If you run `castor start` inside a worktree, the infrastructure
is fully isolated (project name, volumes, networks, ports) without any
configuration. 

Ports are displayed at the end of `castor start`, or run `castor docker:ports`
to see them at any time.

### Builder

Having some composer, yarn or other modifications to make on the project?
Start the builder which will give you access to a container with all these
tools available:

```bash
castor builder
```

### Production images

The application ships as two images, `php` and `nginx`, built from the
"Production stages" of `infrastructure/docker/services/php/Dockerfile`. To
test them locally, on a stack independent from the development one:

```bash
castor start -c prod       # -> http://127.0.0.1:8000
castor destroy -c prod
```

How our own instance is deployed is not part of this repository; a guide
to hosting your own will be.

### Other tasks

Checkout `castor` to have the list of available tasks.
