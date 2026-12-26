// The getting-started assistant (Setup) and the settings' setup page
// (SetupPage).
export const setup: Record<string, string> = {
  // the rail and the frame
  "welcome": "Bienvenue",
  "your profile": "Profil",
  "sound": "Son",
  "your catalog": "Catalogue",
  "your library": "Bibliothèque",
  "your playlists": "Playlists",
  "coverage": "Fiches",
  "first listen": "Première écoute",
  "setup steps": "Étapes de la configuration",
  "step {n}, {title}": "étape {n}, {title}",
  ", done": ", terminée",
  ", skipped": ", passée",
  ", current": ", en cours",
  "profile {name}": "Profil {name}",
  "skipped": "Passée",
  "required": "Obligatoire",
  "can be skipped": "Facultative",
  "step {at} of 9 · ": "Étape {at}/9 · ",
  "About 5 minutes. Everything but sound can be skipped, and redone later from setup, in the header.":
    "Environ 5 minutes. Seul le son est obligatoire : le reste peut être passé, puis fait plus tard depuis la configuration (dans l'en-tête).",
  "back to setup": "Retour à la configuration",
  "back": "Retour",
  "skip for now": "Passer cette étape",
  "done": "Terminé",
  "get started": "Commencer",
  "continue": "Continuer",
  "connect sound to continue": "Connectez le son pour continuer",
  "get the catalog to continue": "Récupérez le catalogue pour continuer",
  "import, or skip for now": "Importez, ou passez cette étape",
  "nothing to pick yet: skip for now": "Rien à choisir pour l'instant : passez cette étape",
  "create the cards, or skip for now": "Créez les fiches, ou passez cette étape",

  // welcome
  "let's get forkstify playing": "Bienvenue dans forkstify",
  "forkstify plays music": "forkstify joue de la musique",
  "by branches": "par branches",
  ": you start from an artist, it plays a few tracks, then offers several directions. You pick one, or let it pick. Either way it tells you why, in one sentence.":
    " : vous partez d'un artiste, il enchaîne quelques titres, puis vous propose plusieurs directions. Vous choisissez, ou vous le laissez choisir. Dans tous les cas, il vous dit pourquoi en une phrase.",
  "You need Spotify Premium": "Spotify Premium est nécessaire",
  "forkstify plays through your own Spotify account. A free account can't be used: better to know now than after ten minutes of setup.":
    "forkstify joue la musique avec votre propre compte Spotify. Un compte gratuit ne suffit pas : autant le savoir maintenant plutôt qu'après dix minutes de configuration.",
  "What this setup does": "Ce que vous allez configurer",
  "Connects Spotify for sound.": "La connexion à Spotify, pour le son.",
  "The only step you can't skip. Nothing to type.": "C'est la seule étape obligatoire, et il n'y a rien à saisir.",
  "Learns what you already know": "Ce que vous connaissez déjà",
  "from your library and playlists. It stays on this computer.": "d'après votre bibliothèque et vos playlists. Ces données restent sur cet ordinateur.",
  "Sets how adventurous it may be": "Jusqu'où il peut s'aventurer",
  "when it chooses for you.": "quand il choisit à votre place.",
  "About 5 minutes. Anything you skip can be done later, on its own, from setup, in the header.":
    "Environ 5 minutes. Chaque étape passée pourra être faite plus tard, séparément, depuis la configuration (dans l'en-tête).",

  // the sound
  "connect Spotify for sound": "Connecter Spotify",
  "forkstify becomes one of your Spotify devices, like a speaker. You choose it from your phone: nothing to type, and no password ever goes through forkstify.":
    "forkstify devient l'un de vos appareils Spotify, comme une enceinte. Vous le sélectionnez depuis votre téléphone : rien à saisir, et votre mot de passe ne passe jamais par forkstify.",
  "what you will see on your phone": "Ce que vous verrez sur votre téléphone",
  "on your phone · connect to a device": "Sur votre téléphone · Se connecter à un appareil",
  "this phone": "Ce téléphone",
  "living room speaker": "Enceinte du salon",
  "Open": "Ouvrez",
  "on your phone": "sur votre téléphone",
  "Tap the": "Touchez l'icône",
  "devices": "appareils",
  "icon": "",
  "Choose": "Choisissez",
  "waiting for your phone…": "En attente de votre téléphone…",
  "my phone doesn't show forkstify": "forkstify n'apparaît pas sur mon téléphone",
  "use the browser instead": "Passer par le navigateur",
  "waiting for your browser…": "En attente du navigateur…",
  "A Spotify page has opened in your browser. Approve it there, then come back here.":
    "Une page Spotify vient de s'ouvrir dans votre navigateur. Validez l'accès, puis revenez ici.",
  "open the page again": "Rouvrir la page",
  "back to the phone way": "Revenir à la méthode par téléphone",
  "Your phone doesn't show forkstify?": "forkstify n'apparaît pas sur votre téléphone ?",
  "Two usual reasons. Your phone and this computer are not on the same Wi-Fi. Or this computer blocks incoming connections: Windows asks “Allow access?” the first time forkstify opens, and some Linux firewalls block it without asking.":
    "C'est souvent pour l'une de ces deux raisons. Votre téléphone et cet ordinateur ne sont pas sur le même Wi-Fi. Ou cet ordinateur bloque les connexions entrantes : Windows demande « Autoriser l'accès ? » au premier lancement de forkstify, et certains pare-feu Linux bloquent sans rien demander.",
  "You don't have to fix it: the browser way works without it.": "Inutile de régler le problème : la connexion par le navigateur fonctionne quand même.",
  "connect through the browser": "Se connecter par le navigateur",
  "keep waiting for my phone": "Continuer d'attendre le téléphone",
  // the phone's reach, as the core watches it (0083)
  "a device is looking for forkstify…": "Un appareil cherche forkstify…",
  "your phone sees forkstify": "Votre téléphone voit forkstify",
  "Choose {device} in the list on your phone.": "Choisissez {device} dans la liste sur votre téléphone.",
  "Your phone found forkstify but can't reach it": "Votre téléphone a trouvé forkstify mais ne peut pas le joindre",
  "ufw, this computer's firewall, turns away the device at {from}.":
    "ufw, le pare-feu de cet ordinateur, refuse l'appareil {from}.",
  "firewalld, this computer's firewall, turns away the device at {from}.":
    "firewalld, le pare-feu de cet ordinateur, refuse l'appareil {from}.",
  "Something on this computer turns away the device at {from}: a firewall, most likely.":
    "Quelque chose sur cet ordinateur refuse l'appareil {from} : sans doute un pare-feu.",
  "Run this once in a terminal: it lets your local network in, on forkstify's port only.":
    "Lancez ceci une fois dans un terminal : votre réseau local pourra entrer, sur le port de forkstify uniquement.",
  "Let TCP port {port} in from your local network, in your firewall's settings.":
    "Dans les réglages de votre pare-feu, autorisez le port TCP {port} depuis votre réseau local.",
  "forkstify keeps waiting: your phone connects as soon as the way is open. Or skip it, the browser way works without it.":
    "forkstify continue d'attendre : votre téléphone se connecte dès que la voie est libre. Ou passez-vous-en, la connexion par le navigateur fonctionne sans.",
  "copied": "Copié",
  "Spotify didn't answer": "Spotify n'a pas répondu",
  "Nothing was changed. Check that this computer is online, then try again.":
    "Rien n'a été modifié. Vérifiez que cet ordinateur est connecté à Internet, puis réessayez.",
  "try again": "Réessayer",
  "connected": "Connecté",
  "connected as {who}": "Connecté en tant que {who}",
  "{device} is now one of your Spotify devices. You can put your phone down.":
    "{device} fait maintenant partie de vos appareils Spotify. Vous pouvez poser votre téléphone.",
  "{device} is already one of your Spotify devices. You can put your phone down.":
    "{device} fait déjà partie de vos appareils Spotify. Vous pouvez poser votre téléphone.",

  // the catalog
  "where should your catalog live?": "Où conserver votre catalogue ?",
  "Your catalog is the artist cards and the links between them: what branches are built from. It starts as a copy of the shared catalog, and it is yours to edit.":
    "Votre catalogue, ce sont les fiches d'artistes et les liens entre eux : c'est avec lui que forkstify construit les branches. Il part d'une copie du catalogue partagé, et il vous appartient : modifiez-le à votre guise.",
  "where your catalog lives": "Emplacement du catalogue",
  "Nothing to create. It works right away.": "Rien à créer, ça fonctionne tout de suite.",
  "in a git repository of yours": "Dans votre propre dépôt git",
  "Any host: GitHub, Forgejo, Gitea, your own server. You keep control of the storage and can sync several computers.":
    "N'importe quel hébergeur : GitHub, Forgejo, Gitea, votre propre serveur. Vous gardez la main sur le stockage et vous pouvez synchroniser plusieurs ordinateurs.",
  "repository address": "Adresse du dépôt",
  "https://… or git@…": "https://… ou git@…",
  "checking…": "Vérification…",
  "check access": "Vérifier l'accès",
  "access token — only if the host asks for one; SSH addresses use your SSH key":
    "Jeton d'accès (seulement si votre hébergeur en demande un ; les adresses SSH utilisent votre clé SSH)",
  "kept on this computer only": "Conservé uniquement sur cet ordinateur",
  "✓ reachable, empty — the shared catalog will be pushed into it": "✓ Accessible et vide : le catalogue partagé y sera copié",
  "✓ reachable — its catalog will be used": "✓ Accessible : son catalogue sera utilisé",
  "I don't have one yet: leave the address empty, and forkstify forks the shared catalog on your GitHub account (gh).":
    "Pas encore de dépôt ? Laissez l'adresse vide : forkstify créera une copie du catalogue partagé sur votre compte GitHub (avec gh).",
  "No repository yet? Create an empty one on your host and paste its address: the shared catalog will be pushed into it.":
    "Pas encore de dépôt ? Créez-en un vide chez votre hébergeur et collez son adresse : le catalogue partagé y sera copié.",
  "on a forkstify hub": "Sur un hub forkstify",
  "An account, and sync with nothing to manage. You sign in in your browser: no password goes through forkstify.":
    "Un compte, et la synchronisation se fait toute seule. Vous vous connectez dans votre navigateur : votre mot de passe ne passe pas par forkstify.",
  "the hub's address": "Adresse du hub",
  "forkstify saves your catalog's changes with git, which signs them. This computer has no git identity yet: it is written in the catalog only.":
    "forkstify enregistre les modifications de votre catalogue avec git, qui les signe d'un nom et d'un e-mail. Cet ordinateur n'en a pas encore : ils ne seront utilisés que pour ce catalogue.",
  "your name": "Votre nom",
  "your email": "Votre e-mail",
  "You can change your mind later without losing anything.": "Vous pourrez changer d'avis plus tard sans rien perdre.",
  "The hub's sign-in page has opened in your browser. Sign in or create your account there, then come back here.":
    "La page de connexion du hub vient de s'ouvrir dans votre navigateur. Connectez-vous ou créez un compte, puis revenez ici.",
  "getting the shared catalog…": "Récupération du catalogue partagé…",
  "your catalog is ready": "Votre catalogue est prêt",
  "use this and get the shared catalog": "Valider et récupérer le catalogue partagé",
  "That didn't work": "Échec",

  // the import
  "import your Spotify library": "Importer votre bibliothèque Spotify",
  "What you liked and who you follow become “what you know”. It is read with the Spotify sign-in of the sound: nothing more to authorize. Usually under a minute; you can stop at any time.":
    "Vos titres likés et les artistes que vous suivez deviennent « ce que vous connaissez ». La lecture passe par la connexion Spotify déjà faite : rien de plus à autoriser. Cela prend en général moins d'une minute, et vous pouvez arrêter à tout moment.",
  "It only reads, and it stays on this computer.": "Lecture seule, et tout reste sur cet ordinateur.",
  "forkstify never posts, never follows, never changes a playlist. What comes from Spotify is never published, not even if you share your catalog later.":
    "forkstify ne publie rien, ne suit personne, ne modifie aucune playlist. Ce qui vient de Spotify n'est jamais publié, même si vous partagez votre catalogue plus tard.",
  "liked tracks": "Titres likés",
  "liked albums": "Albums likés",
  "followed artists": "Artistes suivis",
  "{done} of {total}": "{done}/{total}",
  "import my library": "Importer ma bibliothèque",
  "importing…": "Import en cours…",
  "cancel": "Annuler",
  "Stopped. Nothing was changed.": "Import arrêté. Rien n'a été modifié.",
  "Stopped. Nothing was changed: your previous import stays.": "Import arrêté. Rien n'a été modifié : votre import précédent est conservé.",
  "start again": "Recommencer",
  "Spotify stopped answering on the way": "Spotify a cessé de répondre en cours d'import",
  "imported": "Importé",
  "forkstify knows {count} artist from your library, imported on {when}.":
    "forkstify connaît {count} artiste de votre bibliothèque, importé le {when}.",
  "forkstify knows {count} artists from your library, imported on {when}.":
    "forkstify connaît {count} artistes de votre bibliothèque, importés le {when}.",
  "forkstify now knows {count} artist from your library.": "forkstify connaît maintenant {count} artiste de votre bibliothèque.",
  "forkstify now knows {count} artists from your library.": "forkstify connaît maintenant {count} artistes de votre bibliothèque.",
  "import again": "Importer à nouveau",

  // the playlists
  "which playlists count as known?": "Quelles playlists reflètent vos goûts ?",
  "Tracks in the playlists you check count as music you know, like your liked tracks. Leave out the ones you only follow out of curiosity.":
    "Les titres des playlists cochées compteront comme de la musique que vous connaissez, au même titre que vos likes. Laissez de côté celles que vous suivez par simple curiosité.",
  "Import your library first (step 5): the playlists add to it.": "Importez d'abord votre bibliothèque (étape 5) : les playlists s'y ajoutent.",
  "listing your playlists…": "Récupération de vos playlists…",
  "playlist": "Playlist",
  "tracks": "Titres",
  "by": "Auteur",
  "you": "Vous",
  "someone else": "Quelqu'un d'autre",
  "You have no playlists.": "Vous n'avez aucune playlist.",
  "{n} playlist counts as known": "{n} playlist compte comme connue",
  "{n} playlists count as known": "{n} playlists comptent comme connues",
  "{count} track": "{count} titre",
  "{count} tracks": "{count} titres",
  "your choice is remembered for next time.": "Votre choix sera conservé pour la prochaine fois.",
  "counting {source} · {done} of {total}": "Analyse de {source} · {done}/{total}",
  "counting…": "Analyse…",

  // the comfort zone
  "how far may it go on its own?": "Jusqu'où forkstify peut-il aller seul ?",
  "When a fork comes and you don't choose,": "Quand vient le moment de choisir une branche et que vous ne le faites pas,",
  "forkstify chooses on its own": "forkstify choisit à votre place",
  ". The comfort zone says how close to what you know it has to stay. You can change it at any moment while listening.":
    ". La zone de confort fixe à quel point il doit rester proche de ce que vous connaissez. Vous pourrez la modifier à tout moment pendant l'écoute.",
  "Anything in the catalog can come up, known or not.": "Tout le catalogue peut sortir, connu ou non.",
  "Almost everything it picks will be new to you.": "Presque tout ce qu'il choisira sera nouveau pour vous.",
  "Mostly new, anchored by names you know.": "Surtout du nouveau, avec quelques repères connus.",
  "As much familiar as new.": "Autant de connu que de nouveau.",
  "Mostly what you know, with a new name now and then.": "Surtout du connu, avec une découverte de temps en temps.",
  "It stays inside what you already know.": "Uniquement ce que vous connaissez déjà.",

  // the coverage
  "a card for every artist of your library": "Une fiche pour chaque artiste de votre bibliothèque",
  "Import your library first (step 5): the cards to make come from it.":
    "Importez d'abord votre bibliothèque (étape 5) : c'est d'elle que viennent les fiches à créer.",
  "looking at your catalog…": "Analyse de votre catalogue…",
  "A branch can only start from an artist that has a card.": "Une branche ne peut partir que d'un artiste qui a une fiche.",
  "{with} of your {top} most present artists already have one.": "{with} de vos {top} artistes les plus écoutés en ont déjà une.",
  "forkstify can create the {n} card still missing, in a moment.":
    "forkstify peut créer la fiche manquante, en un instant.",
  "forkstify can create the {n} cards still missing, in a moment.":
    "forkstify peut créer les {n} fiches manquantes, en quelques instants.",
  "every artist of your library has a card": "Tous les artistes de votre bibliothèque ont une fiche",
  "{n} more thing to look for again: forkstify does it behind, once open.":
    "Encore un élément à rechercher : forkstify s'en charge en arrière-plan, une fois ouvert.",
  "{n} more things to look for again: forkstify does them behind, once open.":
    "Encore {n} éléments à rechercher : forkstify s'en charge en arrière-plan, une fois ouvert.",
  "create {n} card": "Créer {n} fiche",
  "create {n} cards": "Créer {n} fiches",
  "creating cards…": "Création des fiches…",
  "vectorizing…": "Analyse des fiches…",
  "vectorizing — the first time, the model downloads (241 MB)": "Analyse des fiches (la première fois, téléchargement du modèle : 241 Mo)",
  "stopped · {n} card kept": "Arrêté · {n} fiche conservée",
  "stopped · {n} cards kept": "Arrêté · {n} fiches conservées",
  "{n} card created": "{n} fiche créée",
  "{n} cards created": "{n} fiches créées",
  "stopped|cards": "Arrêté",
  "stop here": "Arrêter ici",
  "cards already created are kept": "Les fiches déjà créées sont conservées",
  "create the rest": "Créer le reste",
  "or continue: you can do it later from setup, in the header":
    "Ou continuez : vous pourrez le faire plus tard depuis la configuration (dans l'en-tête)",

  // ready
  "you're ready": "Tout est prêt",
  "skipped · redo it from setup, in the header": "Passée · à faire depuis la configuration (dans l'en-tête)",
  "connected · {device}": "Connecté · {device}",
  "ready": "Prêt",
  "what you know": "Ce que vous connaissez",
  "{count} artist": "{count} artiste",
  "{count} artists": "{count} artistes",
  "{n} playlist": "{n} playlist",
  "{n} playlists": "{n} playlists",
  "nothing imported": "Rien d'importé",
  "{n} card created for your library": "{n} fiche créée pour votre bibliothèque",
  "{n} cards created for your library": "{n} fiches créées pour votre bibliothèque",
  "nothing created": "Aucune fiche créée",
  "open forkstify": "Ouvrir forkstify",
  "Then pick an artist on the home page, or let forkstify draw one.":
    "Choisissez ensuite un artiste sur l'accueil, ou laissez forkstify le tirer au sort.",

  // the settings' setup page
  "Redo any step on its own. Nothing else is touched.": "Refaites n'importe quelle étape séparément, sans toucher aux autres.",
  "reading where things stand…": "Vérification…",
  "to do": "À faire",
  "needs “{what}” first": "Nécessite d'abord « {what} »",
  "nothing plays without it": "Indispensable pour écouter",
  "Connect Spotify for sound": "Connecter Spotify pour le son",
  "forkstify becomes one of your Spotify devices. Needs Spotify Premium.":
    "forkstify devient l'un de vos appareils Spotify. Spotify Premium est nécessaire.",
  "reconnect": "Reconnecter",
  "connect": "Connecter",
  "Open Spotify on your phone, tap the devices icon, choose {device}. Nothing to type, and no password goes through forkstify. If your phone doesn't show it, the browser way works too. The same sign-in reads your library: there is nothing else to authorize.":
    "Ouvrez Spotify sur votre téléphone, touchez l'icône des appareils et choisissez {device}. Rien à saisir, et votre mot de passe ne passe pas par forkstify. Si {device} n'apparaît pas, la connexion par le navigateur fonctionne aussi. Cette même connexion donne accès à votre bibliothèque : rien d'autre à autoriser.",
  "the new connection is used from forkstify's next launch": "La nouvelle connexion sera utilisée au prochain lancement de forkstify",
  "your library is read again at forkstify's next launch": "Votre bibliothèque sera relue au prochain lancement de forkstify",
  "your playlists count from forkstify's next launch": "Vos playlists seront prises en compte au prochain lancement de forkstify",
  "recommended": "Recommandé",
  "so it knows what you know": "Pour que forkstify sache ce que vous connaissez",
  "Where your catalog lives": "Emplacement du catalogue",
  "no catalog yet": "Pas encore de catalogue",
  "Your catalog is the artist cards and the links between them. Moving it elsewhere is not in the app yet: from a terminal, `forkstify hub join <address>` moves a git catalog to a hub account.":
    "Votre catalogue, ce sont les fiches d'artistes et les liens entre eux. L'app ne permet pas encore de le déplacer. Depuis un terminal, `forkstify hub join <adresse>` transfère un catalogue git vers un compte du hub.",
  "Import your Spotify library": "Importer votre bibliothèque Spotify",
  "{count} artist known · imported on {when} · stays on this computer": "{count} artiste connu · importé le {when} · reste sur cet ordinateur",
  "{count} artists known · imported on {when} · stays on this computer": "{count} artistes connus · importés le {when} · restent sur cet ordinateur",
  "Liked tracks, liked albums, followed artists. Usually under a minute.":
    "Titres likés, albums likés, artistes suivis. En général moins d'une minute.",
  "re-import my library": "Réimporter ma bibliothèque",
  "import": "Importer",
  "It only reads, with the sound's Spotify sign-in. What comes from Spotify stays on this computer and is never published. You can stop at any time: nothing is changed then.":
    "Lecture seule, avec la connexion Spotify déjà faite. Ce qui vient de Spotify reste sur cet ordinateur et n'est jamais publié. Vous pouvez arrêter à tout moment, sans rien modifier.",
  "when you want": "Quand vous voulez",
  "each has a sensible default": "Chaque réglage a une valeur par défaut",
  "Pick the playlists that count as known": "Choisir les playlists qui reflètent vos goûts",
  "Tracks in the playlists you check count as music you know.": "Les titres des playlists que vous cochez comptent comme de la musique que vous connaissez.",
  "pick again|playlists": "Modifier la sélection",
  "pick": "Choisir",
  "Your own playlists come first. Your choice is remembered for next time.":
    "Vos propres playlists apparaissent en premier. Votre choix sera conservé pour la prochaine fois.",
  "Set your comfort zone": "Régler votre zone de confort",
  "change": "Modifier",
  "How far from what you know forkstify may go when it chooses for you, from 5, {cocoon}, to 0, {exploration}. You can change it at any moment while listening, in the header.":
    "Jusqu'où forkstify peut s'éloigner de ce que vous connaissez quand il choisit pour vous, de 5, {cocoon}, à 0, {exploration}. Vous pouvez la changer à tout moment pendant l'écoute, dans l'en-tête.",
  "A card for every artist of your library": "Une fiche pour chaque artiste de votre bibliothèque",
  "{with} of your {top} most present artists have a card": "{with} de vos {top} artistes les plus écoutés ont une fiche",
  " · {n} more would cover the rest": " · {n} fiche(s) manquante(s)",
  "A card for each artist of your library.": "Une fiche pour chaque artiste de votre bibliothèque.",
  "check again": "Vérifier à nouveau",
  "A branch can only start from an artist that has a card. You can stop at any time: what is created is kept, and what the hub lacks is fetched behind.":
    "Une branche ne peut partir que d'un artiste qui a une fiche. Vous pouvez arrêter à tout moment : les fiches créées sont conservées, et ce qui manque au hub est cherché en arrière-plan.",
  // the artists to identify by hand (0097)
  "{n} artist to identify by hand": "{n} artiste à identifier à la main",
  "{n} artists to identify by hand": "{n} artistes à identifier à la main",
  "{n} set aside": "{n} mis de côté",
  "The hub's files did not recognize them. Find the artist on MusicBrainz and paste the link to their page: the card is made from it. If MusicBrainz does not know them, anyone can add them there — forkstify finds them at the hub's next build.":
    "Les fichiers du hub ne les ont pas reconnus. Trouvez l'artiste sur MusicBrainz et collez le lien de sa page : la fiche est créée à partir de lui. Si MusicBrainz ne le connaît pas, tout le monde peut l'y ajouter — forkstify le trouvera au prochain build du hub.",
  "no artist of that name on MusicBrainz": "aucun artiste de ce nom sur MusicBrainz",
  "MusicBrainz's artist of that name is another Spotify artist": "l'artiste de ce nom sur MusicBrainz est un autre artiste Spotify",
  "its MusicBrainz id is not in the hub's files yet — tried again at their next build": "son identifiant MusicBrainz n'est pas encore dans les fichiers du hub — nouvel essai à leur prochain build",
  "not identified": "non identifié",
  "set aside: no card": "mis de côté : pas de fiche",
  "search them on MusicBrainz": "le chercher sur MusicBrainz",
  "take back": "Reprendre",
  "identify": "Identifier",
  "set aside|artist": "Mettre de côté",
  "no card for this one: no longer counted missing": "pas de fiche pour celui-ci : il n'est plus compté comme manquant",
  "its card is made from the MusicBrainz artist pasted — the Spotify id kept unless you paste another": "sa fiche est créée à partir de l'artiste MusicBrainz collé — l'identifiant Spotify est gardé si vous n'en collez pas un autre",
};
