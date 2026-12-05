# The service's privacy page

Opened on 2026-12-05; its choices settled the same day by
[0043](../decisions/0043-the-service-privacy.md). The text below is what the service
will show at `/privacy`, and what sign-up links to. Placeholders in
brackets are filled **from the service's configuration**, not in the
repository: whoever hosts a service names themselves (the operator, the
contact, the address, where the hosting is) — ours included. The choices
behind the text are listed after it. **Not legal advice**: a reading by someone who knows the GDPR is worth
it before the service opens to others.

---

## Privacy

forkstify's service keeps your catalog and syncs your computers, so that
you need no git. This page says what it keeps, why, for how long, and what
you can do about it. In short: **it keeps what you would otherwise keep in
your own repository, nothing from Spotify, and no tracking.**

### Who is responsible

The service at [SERVICE ADDRESS] is run by [OPERATOR NAME], who is the
data controller. Contact: [CONTACT EMAIL].

The service's code is public, and anyone may host their own: if you use
another service than this one, this page does not apply — ask whoever runs
it.

### What the service keeps

| What | Why | How long |
|---|---|---|
| Your **email address** and a **hash of your password** | To sign you in, to write to you about your account (checking your address, a forgotten password) | As long as your account |
| Your **computers**: the name the app gives them, their system, the app's version, when they last synced | To sync them, to let you sign one out, to tell an app too old to update | As long as your account; a computer signed out is forgotten |
| **Your catalog**: the artist cards you added or changed, your marks | That is the service: keeping them and syncing them | As long as your account |
| **What you listen to**, as forkstify learns it: per artist and per track, a decayed play count, the last time played, your likes, "less often", bans, your connections between artists | To give your listening back to each of your computers | As long as your account |
| The **history** of the above: every version written, and from which computer | To let you see what changed and go back | As long as your account (it may be thinned out with age; this page will say so first) |
| **Discographies** you send: albums and tracks from MusicBrainz | They are shared with every account and may be proposed to the public reference catalog (CC0) | Kept after your account is deleted, without your name: they are MusicBrainz's public data, not yours |
| **Technical logs**: IP address, date, the address requested | Security, and the legal obligations of a host | 12 months |

### What it never keeps

- **Nothing from Spotify.** Your Spotify account, your library, your
  playlists, the match between tracks and Spotify stay on your computer.
  The service never talks to Spotify.
- **No tracking**: no analytics, no advertising, no third-party script.
  The only cookie is the session cookie of the sign-in pages, which the
  service needs to sign you in.
- Your listening is **never sold, never shared, never shown to anyone**.

### Who else sees it

- **Our hosting provider**, which runs the server and its backups, in
  the European Union.
- **Mailjet**, which sends the service's emails — your address and the
  email, nothing else [in the European Union — to verify].
- **The public reference catalog on GitHub** receives, in batches, the
  discographies sent to the service — **without any information about
  who sent them**.

Nobody else. If the law obliges us to hand data to an authority, we will
do it, and only what is required.

### Why we may keep it (legal bases)

- Your account, your catalog, your listening and their history: the
  **contract** between you and the service — signing up is asking for it
  (GDPR, art. 6.1.b).
- The technical logs: a **legitimate interest** in the service's security,
  and the **legal obligation** of a host.
- Discographies: they are **public data** (MusicBrainz, CC0); you send
  them knowing they are shared, as sign-up says.

### Your rights

From the app or by writing to [CONTACT EMAIL], you can:

- **get everything** the service holds about you, in TOML — the same files
  as a git catalog, so you can leave with them (access, portability);
- **correct** your email address;
- **delete your account**: everything personal goes at once — your
  catalog, your listening, its history, your computers. Backups follow
  within 30 days;
- **object** to a processing, or ask for it to be **limited**.

If you think your data is not handled as it should be, you can complain to
the **CNIL** (cnil.fr).

### Security

Passwords are hashed, never kept as they are; everything travels over
HTTPS; each account sees only its own data; backups are encrypted. The
service's code is public, so anyone can read how it does it.

### Inactive accounts

An account none of whose computers has synced for **a year** is deleted,
after an email warning a month before.

### Changes

If this page changes in a way that matters, you will be told by email
before it applies. Last updated: [DATE].

---

## The choices behind the text — settled (Joel, 2026-12-05)

1. **Legal bases**: the contract for the account, the catalog, the
   listening and the history; legitimate interest and the host's legal
   obligation for the logs. No consent to collect: nothing is collected
   that the service does not need.
2. **Retention**: as long as the account; logs 12 months; backups 30
   days after a deletion; an inactive account deleted after **one year**,
   warned a month before.
3. **Discographies**: kept after an account is deleted, without its
   sender — public MusicBrainz data (0042); the pull requests towards the
   reference carry no sender (0041).
4. **No tracking**, the session cookie only — so no cookie banner.
5. **Portability is the TOML export** (0037): the same files as a git
   catalog.
6. **Processors named**: the hosting provider (by category; in the EU,
   Joel, 2026-12-05), Mailjet (where it stores: to verify); GitHub
   receives no personal data.
7. **Languages**: English like the whole interface (0022); a French
   version beside it, since the operator and the first listeners are in
   France — the CNIL expects a text its readers understand.

Also owed, apart from this page: the **record of processing** (a short
internal document, GDPR art. 30), a **data processing agreement** with the
hosting provider and with Mailjet (usually their standard terms), and the
**legal notice** a host publishes in France (LCEN).
