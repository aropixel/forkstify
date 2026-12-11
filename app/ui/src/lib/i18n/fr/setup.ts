// The getting-started assistant (Setup) and the settings' setup page
// (SetupPage).
export const setup: Record<string, string> = {
  // the rail and the frame
  "welcome": "bienvenue",
  "your profile": "ton profil",
  "sound": "son",
  "your catalog": "ton catalogue",
  "your library": "ta bibliothèque",
  "your playlists": "tes playlists",
  "coverage": "couverture",
  "first listen": "première écoute",
  "setup steps": "étapes de la configuration",
  "step {n}, {title}": "étape {n}, {title}",
  ", done": ", faite",
  ", skipped": ", passée",
  ", current": ", en cours",
  "profile {name}": "profil {name}",
  "skipped": "passée",
  "required": "obligatoire",
  "can be skipped": "facultative",
  "step {at} of 9 · ": "étape {at} sur 9 · ",
  "About 5 minutes. Everything but sound can be skipped, and redone later from setup, in the header.":
    "Environ 5 minutes. Tout sauf le son peut être passé, et refait plus tard depuis la configuration, dans l'en-tête.",
  "back to setup": "retour à la configuration",
  "back": "retour",
  "skip for now": "passer pour l'instant",
  "done": "fait",
  "get started": "commencer",
  "continue": "continuer",
  "connect sound to continue": "connecte le son pour continuer",
  "get the catalog to continue": "récupère le catalogue pour continuer",
  "import, or skip for now": "importe, ou passe pour l'instant",
  "nothing to pick yet: skip for now": "rien à choisir pour l'instant : passe cette étape",
  "create the cards, or skip for now": "crée les fiches, ou passe pour l'instant",

  // welcome
  "let's get forkstify playing": "mettons forkstify en route",
  "forkstify plays music": "forkstify joue de la musique",
  "by branches": "par branches",
  ": you start from an artist, it plays a few tracks, then offers several directions. You pick one, or let it pick. Either way it tells you why, in one sentence.":
    " : tu pars d'un artiste, il joue quelques titres, puis propose plusieurs directions. Tu en choisis une, ou tu le laisses choisir. Dans les deux cas, il te dit pourquoi, en une phrase.",
  "You need Spotify Premium": "Il te faut Spotify Premium",
  "forkstify plays through your own Spotify account. A free account can't be used: better to know now than after ten minutes of setup.":
    "forkstify joue via ton propre compte Spotify. Un compte gratuit ne marche pas : mieux vaut le savoir maintenant qu'après dix minutes de configuration.",
  "What this setup does": "Ce que fait cette configuration",
  "Connects Spotify for sound.": "Connecte Spotify pour le son.",
  "The only step you can't skip. Nothing to type.": "La seule étape que tu ne peux pas passer. Rien à taper.",
  "Learns what you already know": "Apprend ce que tu connais déjà",
  "from your library and playlists. It stays on this computer.": "à partir de ta bibliothèque et de tes playlists. Ça reste sur cet ordinateur.",
  "Sets how adventurous it may be": "Règle jusqu'où il peut s'aventurer",
  "when it chooses for you.": "quand il choisit pour toi.",
  "About 5 minutes. Anything you skip can be done later, on its own, from setup, in the header.":
    "Environ 5 minutes. Ce que tu passes peut se faire plus tard, à part, depuis la configuration, dans l'en-tête.",

  // the sound
  "connect Spotify for sound": "connecter Spotify pour le son",
  "forkstify becomes one of your Spotify devices, like a speaker. You choose it from your phone: nothing to type, and no password ever goes through forkstify.":
    "forkstify devient un de tes appareils Spotify, comme une enceinte. Tu le choisis depuis ton téléphone : rien à taper, et aucun mot de passe ne passe jamais par forkstify.",
  "what you will see on your phone": "ce que tu verras sur ton téléphone",
  "on your phone · connect to a device": "sur ton téléphone · se connecter à un appareil",
  "this phone": "ce téléphone",
  "living room speaker": "enceinte du salon",
  "Open": "Ouvre",
  "on your phone": "sur ton téléphone",
  "Tap the": "Touche l'icône",
  "devices": "appareils",
  "icon": "",
  "Choose": "Choisis",
  "waiting for your phone…": "en attente de ton téléphone…",
  "my phone doesn't show forkstify": "mon téléphone n'affiche pas forkstify",
  "use the browser instead": "passer plutôt par le navigateur",
  "waiting for your browser…": "en attente de ton navigateur…",
  "A Spotify page has opened in your browser. Approve it there, then come back here.":
    "Une page Spotify s'est ouverte dans ton navigateur. Accepte-la là-bas, puis reviens ici.",
  "open the page again": "rouvrir la page",
  "back to the phone way": "revenir au téléphone",
  "Your phone doesn't show forkstify?": "Ton téléphone n'affiche pas forkstify ?",
  "Two usual reasons. Your phone and this computer are not on the same Wi-Fi. Or this computer blocks incoming connections: Windows asks “Allow access?” the first time forkstify opens, and some Linux firewalls block it without asking.":
    "Deux raisons habituelles. Ton téléphone et cet ordinateur ne sont pas sur le même Wi-Fi. Ou cet ordinateur bloque les connexions entrantes : Windows demande « Autoriser l'accès ? » la première fois que forkstify s'ouvre, et certains pare-feu Linux le bloquent sans rien demander.",
  "You don't have to fix it: the browser way works without it.": "Tu n'as pas à le réparer : le navigateur marche sans ça.",
  "connect through the browser": "se connecter par le navigateur",
  "keep waiting for my phone": "attendre encore mon téléphone",
  "Spotify didn't answer": "Spotify n'a pas répondu",
  "Nothing was changed. Check that this computer is online, then try again.":
    "Rien n'a changé. Vérifie que cet ordinateur est en ligne, puis réessaie.",
  "try again": "réessayer",
  "connected": "connecté",
  "connected as {who}": "compte connecté : {who}",
  "{device} is now one of your Spotify devices. You can put your phone down.":
    "{device} est maintenant un de tes appareils Spotify. Tu peux poser ton téléphone.",
  "{device} is already one of your Spotify devices. You can put your phone down.":
    "{device} est déjà un de tes appareils Spotify. Tu peux poser ton téléphone.",

  // the catalog
  "where should your catalog live?": "où ranger ton catalogue ?",
  "Your catalog is the artist cards and the links between them: what branches are built from. It starts as a copy of the shared catalog, and it is yours to edit.":
    "Ton catalogue, ce sont les fiches d'artistes et les liens entre elles : ce dont les branches sont faites. Il part d'une copie du catalogue partagé, et il est à toi de le modifier.",
  "where your catalog lives": "où est ton catalogue",
  "Nothing to create. It works right away.": "Rien à créer. Ça marche tout de suite.",
  "in a git repository of yours": "dans un dépôt git à toi",
  "Any host: GitHub, Forgejo, Gitea, your own server. You keep control of the storage and can sync several computers.":
    "N'importe quel hébergeur : GitHub, Forgejo, Gitea, ton propre serveur. Tu gardes la main sur le stockage et tu peux synchroniser plusieurs ordinateurs.",
  "repository address": "adresse du dépôt",
  "https://… or git@…": "https://… ou git@…",
  "checking…": "vérification…",
  "check access": "vérifier l'accès",
  "access token — only if the host asks for one; SSH addresses use your SSH key":
    "jeton d'accès — seulement si l'hébergeur en demande un ; les adresses SSH utilisent ta clé SSH",
  "kept on this computer only": "gardé sur cet ordinateur seulement",
  "✓ reachable, empty — the shared catalog will be pushed into it": "✓ accessible, vide — le catalogue partagé y sera poussé",
  "✓ reachable — its catalog will be used": "✓ accessible — son catalogue sera utilisé",
  "I don't have one yet: leave the address empty, and forkstify forks the shared catalog on your GitHub account (gh).":
    "Tu n'en as pas encore ? Laisse l'adresse vide, et forkstify forke le catalogue partagé sur ton compte GitHub (gh).",
  "No repository yet? Create an empty one on your host and paste its address: the shared catalog will be pushed into it.":
    "Pas encore de dépôt ? Crées-en un vide chez ton hébergeur et colle son adresse : le catalogue partagé y sera poussé.",
  "on a forkstify service": "sur un service forkstify",
  "An account, and sync with nothing to manage. You sign in in your browser: no password goes through forkstify.":
    "Un compte, et la synchronisation sans rien à gérer. Tu te connectes dans ton navigateur : aucun mot de passe ne passe par forkstify.",
  "the service's address": "l'adresse du service",
  "forkstify saves your catalog's changes with git, which signs them. This computer has no git identity yet: it is written in the catalog only.":
    "forkstify enregistre les changements de ton catalogue avec git, qui les signe. Cet ordinateur n'a pas encore d'identité git : elle n'est écrite que dans le catalogue.",
  "your name": "ton nom",
  "your email": "ton e-mail",
  "You can change your mind later without losing anything.": "Tu pourras changer d'avis plus tard sans rien perdre.",
  "The service's sign-in page has opened in your browser. Sign in or create your account there, then come back here.":
    "La page de connexion du service s'est ouverte dans ton navigateur. Connecte-toi ou crée ton compte là-bas, puis reviens ici.",
  "getting the shared catalog…": "récupération du catalogue partagé…",
  "your catalog is ready": "ton catalogue est prêt",
  "use this and get the shared catalog": "choisir ça et récupérer le catalogue partagé",
  "That didn't work": "Ça n'a pas marché",

  // the import
  "import your Spotify library": "importer ta bibliothèque Spotify",
  "What you liked and who you follow become “what you know”. It is read with the Spotify sign-in of the sound: nothing more to authorize. Usually under a minute; you can stop at any time.":
    "Ce que tu as liké et les artistes que tu suis deviennent « ce que tu connais ». C'est lu avec la connexion Spotify du son : rien de plus à autoriser. En général moins d'une minute ; tu peux arrêter à tout moment.",
  "It only reads, and it stays on this computer.": "Ça ne fait que lire, et ça reste sur cet ordinateur.",
  "forkstify never posts, never follows, never changes a playlist. What comes from Spotify is never published, not even if you share your catalog later.":
    "forkstify ne publie rien, ne suit personne, ne modifie aucune playlist. Ce qui vient de Spotify n'est jamais publié, même si tu partages ton catalogue plus tard.",
  "liked tracks": "titres likés",
  "liked albums": "albums likés",
  "followed artists": "artistes suivis",
  "{done} of {total}": "{done} sur {total}",
  "import my library": "importer ma bibliothèque",
  "importing…": "import en cours…",
  "cancel": "annuler",
  "Stopped. Nothing was changed.": "Arrêté. Rien n'a changé.",
  "Stopped. Nothing was changed: your previous import stays.": "Arrêté. Rien n'a changé : ton import précédent reste.",
  "start again": "recommencer",
  "Spotify stopped answering on the way": "Spotify a cessé de répondre en cours de route",
  "imported": "importé",
  "forkstify knows {count} artist from your library, imported on {when}.":
    "forkstify connaît {count} artiste de ta bibliothèque, importé le {when}.",
  "forkstify knows {count} artists from your library, imported on {when}.":
    "forkstify connaît {count} artistes de ta bibliothèque, importés le {when}.",
  "forkstify now knows {count} artist from your library.": "forkstify connaît maintenant {count} artiste de ta bibliothèque.",
  "forkstify now knows {count} artists from your library.": "forkstify connaît maintenant {count} artistes de ta bibliothèque.",
  "import again": "importer à nouveau",

  // the playlists
  "which playlists count as known?": "quelles playlists comptent comme connues ?",
  "Tracks in the playlists you check count as music you know, like your liked tracks. Leave out the ones you only follow out of curiosity.":
    "Les titres des playlists que tu coches comptent comme de la musique que tu connais, comme tes titres likés. Laisse de côté celles que tu ne suis que par curiosité.",
  "Import your library first (step 5): the playlists add to it.": "Importe d'abord ta bibliothèque (étape 5) : les playlists s'y ajoutent.",
  "listing your playlists…": "récupération de tes playlists…",
  "playlist": "playlist",
  "tracks": "titres",
  "by": "de",
  "you": "toi",
  "someone else": "quelqu'un d'autre",
  "You have no playlists.": "Tu n'as aucune playlist.",
  "{n} playlist counts as known": "{n} playlist compte comme connue",
  "{n} playlists count as known": "{n} playlists comptent comme connues",
  "{count} track": "{count} titre",
  "{count} tracks": "{count} titres",
  "your choice is remembered for next time.": "ton choix est gardé pour la prochaine fois.",
  "counting {source} · {done} of {total}": "comptage {source} · {done} sur {total}",
  "counting…": "comptage…",

  // the comfort zone
  "how far may it go on its own?": "jusqu'où peut-il aller seul ?",
  "When a fork comes and you don't choose,": "Quand il faut choisir une branche et que tu ne le fais pas,",
  "forkstify chooses on its own": "forkstify choisit seul",
  ". The comfort zone says how close to what you know it has to stay. You can change it at any moment while listening.":
    ". La zone de confort dit à quel point il doit rester près de ce que tu connais. Tu peux la changer à tout moment pendant l'écoute.",
  "exploration": "exploration",
  "adventurous": "aventureux",
  "curious": "curieux",
  "balanced": "équilibré",
  "careful": "prudent",
  "cocoon": "cocon",
  "Anything in the catalog can come up, known or not.": "Tout le catalogue peut venir, connu ou pas.",
  "Almost everything it picks will be new to you.": "Presque tout ce qu'il choisit sera nouveau pour toi.",
  "Mostly new, anchored by names you know.": "Surtout du nouveau, ancré par des noms que tu connais.",
  "As much familiar as new.": "Autant de connu que de nouveau.",
  "Mostly what you know, with a new name now and then.": "Surtout ce que tu connais, avec un nouveau nom de temps en temps.",
  "It stays inside what you already know.": "Il reste dans ce que tu connais déjà.",

  // the coverage
  "cover the artists you play most": "couvrir les artistes que tu écoutes le plus",
  "Import your library first (step 5): the cards to make come from it.":
    "Importe d'abord ta bibliothèque (étape 5) : les fiches à créer en viennent.",
  "looking at your catalog…": "lecture de ton catalogue…",
  "A branch can only start from an artist that has a card.": "Une branche ne peut partir que d'un artiste qui a une fiche.",
  "{with} of your {top} most present artists already have one.": "{with} de tes {top} artistes les plus présents en ont déjà une.",
  "forkstify can create {n} more card to cover the rest, about 3 seconds each.":
    "forkstify peut créer {n} fiche de plus pour couvrir le reste, environ 3 secondes chacune.",
  "forkstify can create {n} more cards to cover the rest, about 3 seconds each.":
    "forkstify peut créer {n} fiches de plus pour couvrir le reste, environ 3 secondes chacune.",
  "every artist you play often has a card": "chaque artiste que tu écoutes souvent a une fiche",
  "{n} more after these, for another time.": "encore {n} après celles-ci, pour une autre fois.",
  "create {n} card": "créer {n} fiche",
  "create {n} cards": "créer {n} fiches",
  "creating cards…": "création des fiches…",
  "vectorizing…": "vectorisation…",
  "vectorizing — the first time, the model downloads (241 MB)": "vectorisation — la première fois, le modèle se télécharge (241 Mo)",
  "stopped · {n} card kept": "arrêté · {n} fiche gardée",
  "stopped · {n} cards kept": "arrêté · {n} fiches gardées",
  "{n} card created": "{n} fiche créée",
  "{n} cards created": "{n} fiches créées",
  "stopped": "arrêté",
  "stop here": "arrêter ici",
  "cards already created are kept": "les fiches déjà créées sont gardées",
  "create the rest": "créer le reste",
  "or continue: you can do it later from setup, in the header":
    "ou continue : tu pourras le faire plus tard depuis la configuration, dans l'en-tête",

  // ready
  "you're ready": "c'est prêt",
  "skipped · redo it from setup, in the header": "passée · à refaire depuis la configuration, dans l'en-tête",
  "connected · {device}": "connecté · {device}",
  "ready": "prêt",
  "what you know": "ce que tu connais",
  "{count} artist": "{count} artiste",
  "{count} artists": "{count} artistes",
  "{n} playlist": "{n} playlist",
  "{n} playlists": "{n} playlists",
  "nothing imported": "rien d'importé",
  "{n} card created for your most played artists": "{n} fiche créée pour tes artistes les plus écoutés",
  "{n} cards created for your most played artists": "{n} fiches créées pour tes artistes les plus écoutés",
  "nothing created": "rien de créé",
  "open forkstify": "ouvrir forkstify",
  "Then pick an artist on the home page, or let forkstify draw one.":
    "Ensuite, choisis un artiste sur l'accueil, ou laisse forkstify en tirer un.",

  // the settings' setup page
  "Redo any step on its own. Nothing else is touched.": "Refais n'importe quelle étape à part. Rien d'autre n'est touché.",
  "reading where things stand…": "vérification…",
  "to do": "à faire",
  "needs “{what}” first": "il faut d'abord « {what} »",
  "nothing plays without it": "rien ne joue sans ça",
  "Connect Spotify for sound": "Connecter Spotify pour le son",
  "forkstify becomes one of your Spotify devices. Needs Spotify Premium.":
    "forkstify devient un de tes appareils Spotify. Il faut Spotify Premium.",
  "reconnect": "reconnecter",
  "connect": "connecter",
  "Open Spotify on your phone, tap the devices icon, choose {device}. Nothing to type, and no password goes through forkstify. If your phone doesn't show it, the browser way works too. The same sign-in reads your library: there is nothing else to authorize.":
    "Ouvre Spotify sur ton téléphone, touche l'icône des appareils, choisis {device}. Rien à taper, et aucun mot de passe ne passe par forkstify. Si ton téléphone ne l'affiche pas, le navigateur marche aussi. La même connexion lit ta bibliothèque : il n'y a rien d'autre à autoriser.",
  "the new connection is used from forkstify's next launch": "la nouvelle connexion sert dès le prochain lancement de forkstify",
  "your library is read again at forkstify's next launch": "ta bibliothèque est relue au prochain lancement de forkstify",
  "your playlists count from forkstify's next launch": "tes playlists comptent dès le prochain lancement de forkstify",
  "recommended": "recommandé",
  "so it knows what you know": "pour qu'il sache ce que tu connais",
  "Where your catalog lives": "Où est ton catalogue",
  "no catalog yet": "pas encore de catalogue",
  "Your catalog is the artist cards and the links between them. Moving it elsewhere is not in the app yet: from a terminal, `forkstify service join <address>` moves a git catalog to a service account.":
    "Ton catalogue, ce sont les fiches d'artistes et les liens entre elles. Le déplacer ailleurs n'est pas encore dans l'app : depuis un terminal, `forkstify service join <adresse>` déplace un catalogue git vers un compte du service.",
  "Import your Spotify library": "Importer ta bibliothèque Spotify",
  "{count} artist known · imported on {when} · stays on this computer": "{count} artiste connu · importé le {when} · reste sur cet ordinateur",
  "{count} artists known · imported on {when} · stays on this computer": "{count} artistes connus · importés le {when} · restent sur cet ordinateur",
  "Liked tracks, liked albums, followed artists. Usually under a minute.":
    "Titres likés, albums likés, artistes suivis. En général moins d'une minute.",
  "re-import my library": "réimporter ma bibliothèque",
  "import": "importer",
  "It only reads, with the sound's Spotify sign-in. What comes from Spotify stays on this computer and is never published. You can stop at any time: nothing is changed then.":
    "Ça ne fait que lire, avec la connexion Spotify du son. Ce qui vient de Spotify reste sur cet ordinateur et n'est jamais publié. Tu peux arrêter à tout moment : rien n'est changé alors.",
  "when you want": "quand tu veux",
  "each has a sensible default": "chacune a une valeur par défaut raisonnable",
  "Pick the playlists that count as known": "Choisir les playlists qui comptent comme connues",
  "Tracks in the playlists you check count as music you know.": "Les titres des playlists que tu coches comptent comme de la musique que tu connais.",
  "pick again": "choisir à nouveau",
  "pick": "choisir",
  "Your own playlists come first. Your choice is remembered for next time.":
    "Tes propres playlists viennent en premier. Ton choix est gardé pour la prochaine fois.",
  "Set your comfort zone": "Régler ta zone de confort",
  "change": "changer",
  "How far from what you know forkstify may go when it chooses for you, from 5, {cocoon}, to 0, {exploration}. You can change it at any moment while listening, in the header.":
    "Jusqu'où forkstify peut s'éloigner de ce que tu connais quand il choisit pour toi, de 5, {cocoon}, à 0, {exploration}. Tu peux la changer à tout moment pendant l'écoute, dans l'en-tête.",
  "Cover the artists you play most": "Couvrir les artistes que tu écoutes le plus",
  "{with} of your {top} most present artists have a card": "{with} de tes {top} artistes les plus présents ont une fiche",
  " · {n} more would cover the rest": " · encore {n} pour couvrir le reste",
  "A card for each artist you play often.": "Une fiche pour chaque artiste que tu écoutes souvent.",
  "check again": "vérifier à nouveau",
  "A branch can only start from an artist that has a card. About 3 seconds each. You can stop at any time: what is created is kept.":
    "Une branche ne peut partir que d'un artiste qui a une fiche. Environ 3 secondes chacune. Tu peux arrêter à tout moment : ce qui est créé est gardé.",
};
