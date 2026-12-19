// The settings' engine page (0050, 0051).
export const engine: Record<string, string> = {
  // the page
  "reading the numbers…": "lecture des nombres…",
  "the engine, laid bare": "sous le capot",
  "Every number forkstify uses to choose a track or build a branch. Each one says what it does in plain words. Click a bar to change it, or use − and + for a fine step; the small mark under a bar is the default.":
    "Tous les nombres dont forkstify se sert pour choisir un titre ou construire une branche. Chacun dit ce qu'il fait avec des mots simples. Clique dans une barre pour le changer, ou utilise − et + pour un réglage fin ; le petit repère sous une barre est la valeur par défaut.",
  "They are the": "Ils forment la section",
  "section of": "de",
  ": this page writes there, nothing else. Nothing moves until you press":
    " : cette page écrit là, et nulle part ailleurs. Rien ne bouge tant que tu n'appuies pas sur",
  ": then the file is written and the engine uses the new numbers at once, from the next draw.":
    " : le fichier est alors écrit et le moteur utilise les nouveaux nombres tout de suite, dès le prochain tirage.",
  "1 changed from the defaults": "1 réglage modifié",
  "{n} changed from the defaults": "{n} réglages modifiés",
  "all at their defaults": "tout est aux valeurs par défaut",
  "reset all to defaults": "tout remettre par défaut",
  "hide": "masquer",
  "show {n} setting": "afficher {n} réglage",
  "show {n} settings": "afficher les {n} réglages",

  // a row
  "changed": "modifié",
  "back to {value}": "revenir à {value}",
  "the exact opposite": "l'inverse exact",
  "and": "et",
  "floor above ceiling: the lowest is higher than the highest": "plancher au-dessus du plafond : le plus bas dépasse le plus haut",
  "out of range: {range}": "hors limites : {range}",
  "lower {key}": "baisser {key}",
  "raise {key}": "monter {key}",
  "cocoon · 5": "cocon · 5",
  "exploration · 0": "exploration · 0",
  "exact opposite of “less often”": "inverse exact de « moins souvent »",

  // units and ranges
  "days": "jours",
  "plays": "écoutes",
  "artists": "artistes",
  "s": "s",
  "0 to 1": "de 0 à 1",
  "above 0": "au-dessus de 0",
  "above 0, up to 1": "au-dessus de 0, jusqu'à 1",
  "0 for the mirror, or 1 and above": "0 pour l'inverse exact, ou 1 et plus",
  "2 and above": "2 et plus",
  "0 and above": "0 et plus",
  "−1 to 1": "de −1 à 1",
  "1 and above": "1 et plus",
  "20 and above": "20 et plus",

  // 1 · rest
  "rest": "repos",
  "what you just heard steps back for a while": "ce que tu viens d'entendre se fait discret un moment",
  "How much a track is held back once played": "À quel point un titre est mis en retrait après écoute",
  "Right after it plays, a track keeps only this share of its chances to come up again. 0.1 means one chance in ten.":
    "Juste après son passage, un titre ne garde que cette part de ses chances de revenir. 0.1 veut dire une chance sur dix.",
  "How fast a track comes back": "En combien de temps un titre revient",
  "After this many days, a track has won back half of what it lost.": "Au bout de ce nombre de jours, un titre a regagné la moitié de ce qu'il avait perdu.",
  "How much an artist is held back once heard": "À quel point un artiste est mis en retrait après écoute",
  "Right after you hear an artist, they keep only this share of their chances to open a new branch.":
    "Juste après que tu l'as entendu, un artiste ne garde que cette part de ses chances d'ouvrir une nouvelle branche.",
  "How fast an artist comes back": "En combien de temps un artiste revient",
  "After this many days, an artist has won back half of what they lost.": "Au bout de ce nombre de jours, un artiste a regagné la moitié de ce qu'il avait perdu.",
  "after playing, a track restarts at {track} of its weight and an artist at {artist}, then both climb back to 1":
    "après écoute, un titre repart à {track} de son poids et un artiste à {artist}, puis les deux remontent jusqu'à 1",
  "today": "aujourd'hui",
  "30 days": "30 jours",
  "a track": "un titre",
  "an artist": "un artiste",
  "share of weight kept, day after day": "part des chances conservée, jour après jour",

  // 2 · taste
  "taste": "goût",
  "what “more often” and “less often” do": "ce que font « plus souvent » et « moins souvent »",
  "Strength of “less often”": "Force de « moins souvent »",
  "Each time you say “less often”, the artist's chances are multiplied by this. ×0.7 means 30% fewer.":
    "Chaque fois que tu dis « moins souvent », les chances de l'artiste sont multipliées par ce nombre. ×0.7 veut dire 30 % de moins.",
  "Strength of “more often”": "Force de « plus souvent »",
  "Set as the exact opposite of “less often”: one “more often” cancels one “less often”.":
    "Réglé comme l'inverse exact de « moins souvent » : un « plus souvent » annule un « moins souvent ».",
  "Each time you say “more often”, the artist's chances are multiplied by this.":
    "Chaque fois que tu dis « plus souvent », les chances de l'artiste sont multipliées par ce nombre.",
  "How low an artist can sink": "Jusqu'où un artiste peut descendre",
  "However often you say “less often”, an artist never drops under this. Nobody vanishes for good.":
    "Même après beaucoup de « moins souvent », un artiste ne descend jamais sous ce niveau. Personne ne disparaît pour de bon.",
  "How high an artist can climb": "Jusqu'où un artiste peut monter",
  "However often you say “more often”, an artist never rises above this. Nobody takes over.":
    "Même après beaucoup de « plus souvent », un artiste ne dépasse jamais ce niveau. Personne ne prend toute la place.",
  "notches from the floor to the ceiling": "des crans, du plancher au plafond",
  "floor {n}": "plancher {n}",
  "ceiling {n}": "plafond {n}",
  "each “less often” moves an artist one notch left, each “more often” one notch right, between the floor and the ceiling":
    "chaque « moins souvent » déplace l'artiste d'un cran vers la gauche, chaque « plus souvent » d'un cran vers la droite, entre le plancher et le plafond",

  // 3 · familiarity
  "familiarity": "familiarité",
  "how well forkstify thinks you know an artist": "à quel point forkstify pense que tu connais un artiste",
  "Plays it takes to half-know an artist": "Écoutes pour connaître un artiste à moitié",
  "After this many plays, forkstify considers you know an artist halfway. Later plays still count, less and less.":
    "Au bout de ce nombre d'écoutes, forkstify considère que tu connais l'artiste à moitié. Les suivantes comptent encore, de moins en moins.",
  "How fast old plays are forgotten": "En combien de temps les vieilles écoutes s'oublient",
  "A play this many days old counts half as much as one from today. 182.5 days is six months.":
    "Une écoute vieille de ce nombre de jours compte moitié moins qu'une écoute d'aujourd'hui. 182.5 jours, c'est six mois.",
  "familiarity rises with plays and reaches one half at {n} plays": "la familiarité monte avec les écoutes et atteint la moitié à {n} écoutes",
  "familiarity, by number of plays still counted": "familiarité, selon le nombre d'écoutes encore comptées",
  "a play counts for half after {n} days": "une écoute compte moitié moins au bout de {n} jours",
  "1 year": "1 an",
  "2 years": "2 ans",
  "what one play still counts for, as it ages": "ce que compte encore une écoute, à mesure qu'elle vieillit",

  // 4 · the draw
  "the draw": "le tirage",
  "which of an artist's tracks get picked": "quels titres d'un artiste sont choisis",
  "for 1 top, a draw weighs…": "pour 1 titre phare, un tirage pèse…",
  "liked is read at comfort {comfort}, the one set at the top of the window": "« liké » est lu au confort {comfort}, celui réglé en haut de la fenêtre",
  "for 1 top track, a liked track weighs {liked} and a discography track {tail}":
    "pour 1 titre phare, un titre liké pèse {liked} et un titre du reste de la discographie {tail}",
  "top": "top",
  "liked": "liké",
  "discography": "discographie",
  "An artist's top tracks": "Les titres phares d'un artiste",
  "The reference: the two below are read against it.": "La référence : les deux suivants se lisent par rapport à elle.",
  "Tracks you liked": "Les titres que tu as likés",
  "How many times more likely than a top. Two values: one for comfort 5 (cocoon), one for comfort 0 (exploration). In between, it slides from one to the other.":
    "Combien de fois plus de chances qu'un titre phare. Deux valeurs : l'une pour le confort 5 (cocon), l'autre pour le confort 0 (exploration). Entre les deux, on glisse de l'une à l'autre.",
  "The rest of the discography": "Le reste de la discographie",
  "The chances of any other track, the deep cuts. 0.25 means four times less likely than a top.":
    "Les chances de n'importe quel autre titre, les moins connus. 0.25 veut dire quatre fois moins de chances qu'un titre phare.",

  // 5 · the journey
  "the journey": "le parcours",
  "how the branches read where you have been": "comment les branches lisent là où tu es passé",
  "How far back “stay in the universe” looks": "Jusqu'où « rester dans l'univers » regarde en arrière",
  "That branch looks at the artists you just went through. One played this many artists ago counts half as much as the latest.":
    "Cette branche regarde les artistes que tu viens de traverser. Celui joué il y a ce nombre d'artistes compte moitié moins que le dernier.",
  "How many favourites “your regulars” picks from": "Parmi combien de favoris « tes habitués » choisit",
  "That branch offers two artists, drawn among the ones you know best. A bigger group means more variety.":
    "Cette branche propose deux artistes, tirés parmi ceux que tu connais le mieux. Plus le groupe est grand, plus c'est varié.",
  "How often artists to discover come up": "À quelle fréquence les artistes à découvrir reviennent",
  "Artists to discover are the cards you have neither added nor excluded, the shared catalog's new ones among them. Their chances are multiplied by this: ×1 like any other, ×0.5 half as often, ×0 never. Two values: comfort 5 (cocoon) and comfort 0 (exploration).":
    "Les artistes à découvrir sont les fiches que tu n'as ni ajoutées ni exclues, dont les nouvelles du catalogue partagé. Leurs chances sont multipliées par ce nombre : ×1 comme les autres, ×0.5 deux fois moins souvent, ×0 jamais. Deux valeurs : confort 5 (cocon) et confort 0 (exploration).",

  // 6 · the home
  "the home": "l'accueil",
  "where the five doors look": "où regardent les cinq portes",
  "From how familiar an artist counts as known well": "À partir de quelle familiarité un artiste est bien connu",
  "“Far from your habits” counts its links from the artists you know at least this well, from 0 (never heard) to 1 (your closest).":
    "« Loin de tes habitudes » compte ses liens depuis les artistes que tu connais au moins à ce point, de 0 (jamais écouté) à 1 (tes plus proches).",
  "Under how familiar an artist is little known": "Sous quelle familiarité un artiste est peu connu",
  "“Far from your habits” only proposes artists you know less than this. 0.2 keeps the barely heard and the never played.":
    "« Loin de tes habitudes » ne propose que des artistes que tu connais moins que ça. 0.2 garde les à peine écoutés et les jamais écoutés.",
  "How many links away “far from your habits” looks": "À combien de liens « loin de tes habitudes » regarde",
  "The door proposes an artist at most this many links from one you know well. 1 keeps only the ones tied straight to them.":
    "La porte propose un artiste à ce nombre de liens au plus d'un artiste que tu connais bien. 1 ne garde que ceux qui lui sont directement liés.",
  "How long an added artist stays new": "Combien de temps un artiste ajouté reste nouveau",
  "“New in my catalog” proposes the artists you added in the last this many days.":
    "« Nouveau dans mon catalogue » propose les artistes que tu as ajoutés depuis ce nombre de jours.",

  // 7 · the journey by album
  "the journey by album": "le parcours à l'album",
  "a whole album, then three albums to choose from": "un album entier, puis trois albums au choix",
  "How much of an album makes it listened": "Quelle part d'un album le compte comme écouté",
  "An album counts as listened to whole once this share of its tracks played to their end: 0.6 is six tracks of ten. Its listens make it more familiar, and step it back for a while.":
    "Un album compte comme écouté en entier quand cette part de ses titres a été jouée jusqu'au bout : 0.6, c'est six titres sur dix. Ses écoutes le rendent plus familier, et le mettent en retrait un moment.",
  "What an album heard today keeps": "Ce que garde un album écouté aujourd'hui",
  "An album listened to today keeps this share of its chances at the next forks, then gets the rest back. 0 would hide it for a while; 1 would not step it back at all.":
    "Un album écouté aujourd'hui garde cette part de ses chances aux embranchements suivants, puis récupère le reste. 0 le cacherait un moment ; 1 ne le mettrait pas du tout en retrait.",
  "How fast an album heard comes back": "À quelle vitesse un album écouté revient",
  "After this many days, an album listened to whole has half of what it lost back.":
    "Au bout de ce nombre de jours, un album écouté en entier a récupéré la moitié de ce qu'il avait perdu.",
  "How much more a liked album comes up": "Combien un album liké revient plus souvent",
  "A liked album's chances at the fork are multiplied by this. ×1 changes nothing.":
    "Les chances d'un album liké à l'embranchement sont multipliées par ce nombre. ×1 ne change rien.",

  // 8 · the adventurous leap
  "the adventurous leap": "le saut aventureux",
  "jumping to an artist no card links to": "sauter vers un artiste qu'aucune fiche ne relie",
  "How alike two artists must sound for a leap": "À quel point deux artistes doivent se ressembler pour un saut",
  "forkstify scores how alike two artists sound, from 0 (nothing in common) to 1 (identical). Under this score it never leaps. Two values: comfort 5 and comfort 0.":
    "forkstify note la ressemblance sonore de deux artistes, de 0 (rien en commun) à 1 (identiques). Sous cette note, il ne saute jamais. Deux valeurs : confort 5 et confort 0.",
  "How alike to leap with no genre in common": "À quel point pour sauter sans genre en commun",
  "Between the two scores, a leap is allowed only if the artists share a genre. Above this one, sounding alike is enough.":
    "Entre les deux notes, le saut n'est permis que si les artistes partagent un genre. Au-dessus de celle-ci, la ressemblance suffit.",
  "comfort used for the diagram": "confort utilisé pour le schéma",
  "at comfort": "au confort",
  "diagram at comfort {n}, {word}": "schéma au confort {n}, {word}",
  "at comfort {n}: no leap under {low}, leap if a genre is shared up to {high}, free leap above":
    "au confort {n} : pas de saut sous {low}, saut si un genre est partagé jusqu'à {high}, saut libre au-dessus",
  "under {low} · no leap": "sous {low} · pas de saut",
  "{low} to {high} · leap if a genre is shared": "de {low} à {high} · saut si un genre est partagé",
  "above {high} · leap": "au-dessus de {high} · saut",

  // 9 · Spotify
  "what is kept from Spotify, and for how long": "ce qui est gardé de Spotify, et combien de temps",
  "How long a Spotify match is kept": "Combien de temps une association Spotify est gardée",
  "forkstify matches each artist's albums with Spotify, then does it again after this many days. Spotify's terms forbid keeping its content for good.":
    "forkstify associe les albums de chaque artiste à ceux de Spotify, puis recommence au bout de ce nombre de jours. Les conditions de Spotify interdisent de garder son contenu indéfiniment.",

  // 10 · legacy
  "legacy": "anciens réglages",
  "under review · these may be withdrawn": "à l'étude · ces réglages pourraient être retirés",
  "Door weight": "Poids d'une porte",
  "A door's weight on its own. Doors were withdrawn from the card format.": "Le poids d'une porte à elle seule. Les portes ont été retirées du format des fiches.",
  "Door bonus": "Bonus de porte",
  "What a door is multiplied by when the branch heads its way.": "Ce par quoi une porte est multipliée quand la branche va dans sa direction.",
  "Warm-up pause": "Pause de préchauffage",
  "The pause between two artists the background warm-up prepares. Sized for the old Web API.":
    "La pause entre deux artistes que prépare le préchauffage en arrière-plan. Dimensionnée pour l'ancienne Web API.",

  // the apply bar
  "1 not applied yet": "1 réglage pas encore appliqué",
  "{n} not applied yet": "{n} réglages pas encore appliqués",
  "discard": "annuler les modifications",
  "fix the values in red to apply": "corrige les valeurs en rouge pour appliquer",
  "applied, in force now": "appliqué, en vigueur maintenant",
  "the numbers on this page are those in force": "les nombres de cette page sont ceux en vigueur",
  "apply": "appliquer",
  "not applied: the file refused it": "non appliqué : le fichier l'a refusé",
  "listening to a patch": "écouter un patch",
  "a journey through a patch's artists, a few others mixed in": "un voyage parmi les artistes d'un patch, quelques autres mêlés",
  "How often an artist from outside the patch comes in": "À quelle fréquence un artiste hors du patch entre",
  "In every branch of a journey framed by a patch, each artist's place goes to one from outside it with this chance: 0.1 is one place in ten. Never more than half. Two values: comfort 5 (cocoon) and comfort 0 (exploration).": "Dans chaque branche d'un voyage cadré par un patch, chaque place d'artiste revient à un artiste hors du patch avec cette chance : 0.1, c'est une place sur dix. Jamais plus de la moitié. Deux valeurs : confort 5 (cocon) et confort 0 (exploration).",
  "How far from the patch it may be": "À quelle distance du patch il peut être",
  "An artist from outside is at most this many links from the patch artist just before it. 1 keeps only the ones tied straight to it.": "Un artiste hors du patch est au plus à ce nombre de liens de l'artiste du patch juste avant lui. 1 ne garde que ceux qui lui sont liés directement.",
  "0 to 0.5": "de 0 à 0.5",
};
