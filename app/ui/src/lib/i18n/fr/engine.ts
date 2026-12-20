// The settings' engine page (0050, 0051).
export const engine: Record<string, string> = {
  // the page
  "reading the numbers…": "Chargement des réglages…",
  "the engine, laid bare": "Sous le capot",
  "Every number forkstify uses to choose a track or build a branch. Each one says what it does in plain words. Click a bar to change it, or use − and + for a fine step; the small mark under a bar is the default.":
    "Tous les nombres dont forkstify se sert pour choisir un titre ou construire une branche, chacun expliqué simplement. Cliquez sur une barre pour modifier la valeur, ou utilisez − et + pour l'ajuster finement. Le petit repère sous chaque barre indique la valeur par défaut.",
  "They are the": "Ces réglages forment la section",
  "section of": "du fichier",
  ": this page writes there, nothing else. Nothing moves until you press":
    ". Cette page n'écrit nulle part ailleurs, et rien ne change tant que vous n'appuyez pas sur",
  ": then the file is written and the engine uses the new numbers at once, from the next draw.":
    " : le fichier est alors enregistré, et le moteur applique les nouvelles valeurs dès le prochain tirage.",
  "1 changed from the defaults": "1 réglage modifié",
  "{n} changed from the defaults": "{n} réglages modifiés",
  "all at their defaults": "Toutes les valeurs par défaut",
  "reset all to defaults": "Tout réinitialiser",
  "hide": "Masquer",
  "show {n} setting": "Afficher {n} réglage",
  "show {n} settings": "Afficher {n} réglages",

  // a row
  "changed": "Modifié",
  "back to {value}": "Revenir à {value}",
  "the exact opposite": "L'inverse exact",
  "and": "et",
  "floor above ceiling: the lowest is higher than the highest": "Le plancher dépasse le plafond : la valeur minimale est plus haute que la valeur maximale.",
  "out of range: {range}": "Hors limites ({range})",
  "lower {key}": "Diminuer {key}",
  "raise {key}": "Augmenter {key}",
  "cocoon · 5": "cocon · 5",
  "exploration · 0": "exploration · 0",
  "exact opposite of “less often”": "Inverse exact de « moins souvent »",

  // units and ranges
  "days": "jours",
  "plays": "écoutes",
  "artists|unit": "artistes",
  "s": "s",
  "0 to 1": "de 0 à 1",
  "above 0": "plus de 0",
  "above 0, up to 1": "plus de 0, jusqu'à 1",
  "0 for the mirror, or 1 and above": "0 pour l'inverse exact, sinon 1 ou plus",
  "2 and above": "2 ou plus",
  "0 and above": "0 ou plus",
  "−1 to 1": "de −1 à 1",
  "1 and above": "1 ou plus",
  "20 and above": "20 ou plus",

  // 1 · rest
  "rest": "Repos",
  "what you just heard steps back for a while": "Ce que vous venez d'entendre se fait oublier un moment",
  "How much a track is held back once played": "À quel point un titre est mis en retrait après écoute",
  "Right after it plays, a track keeps only this share of its chances to come up again. 0.1 means one chance in ten.":
    "Juste après son passage, un titre ne garde que cette part de ses chances de revenir. 0,1 = une chance sur dix.",
  "How fast a track comes back": "En combien de temps un titre revient",
  "After this many days, a track has won back half of what it lost.": "Au bout de ce nombre de jours, un titre a regagné la moitié de ce qu'il avait perdu.",
  "How much an artist is held back once heard": "À quel point un artiste est mis en retrait après écoute",
  "Right after you hear an artist, they keep only this share of their chances to open a new branch.":
    "Juste après son passage, un artiste ne garde que cette part de ses chances d'ouvrir une nouvelle branche.",
  "How fast an artist comes back": "En combien de temps un artiste revient",
  "After this many days, an artist has won back half of what they lost.": "Au bout de ce nombre de jours, un artiste a regagné la moitié de ce qu'il avait perdu.",
  "after playing, a track restarts at {track} of its weight and an artist at {artist}, then both climb back to 1":
    "Après écoute, un titre repart à {track} de ses chances et un artiste à {artist}, puis les deux remontent jusqu'à 1.",
  "today": "aujourd'hui",
  "30 days": "30 jours",
  "a track": "un titre",
  "an artist": "un artiste",
  "share of weight kept, day after day": "Part des chances retrouvée, jour après jour",

  // 2 · taste
  "taste": "Goûts",
  "what “more often” and “less often” do": "L'effet de « plus souvent » et « moins souvent »",
  "Strength of “less often”": "Force de « moins souvent »",
  "Each time you say “less often”, the artist's chances are multiplied by this. ×0.7 means 30% fewer.":
    "À chaque « moins souvent », les chances de l'artiste sont multipliées par ce nombre. ×0,7 = 30 % de chances en moins.",
  "Strength of “more often”": "Force de « plus souvent »",
  "Set as the exact opposite of “less often”: one “more often” cancels one “less often”.":
    "Réglé comme l'inverse exact de « moins souvent » : un « plus souvent » annule un « moins souvent ».",
  "Each time you say “more often”, the artist's chances are multiplied by this.":
    "À chaque « plus souvent », les chances de l'artiste sont multipliées par ce nombre.",
  "How low an artist can sink": "Jusqu'où un artiste peut descendre",
  "However often you say “less often”, an artist never drops under this. Nobody vanishes for good.":
    "Même après beaucoup de « moins souvent », un artiste ne descend jamais sous ce niveau. Personne ne disparaît pour de bon.",
  "How high an artist can climb": "Jusqu'où un artiste peut monter",
  "However often you say “more often”, an artist never rises above this. Nobody takes over.":
    "Même après beaucoup de « plus souvent », un artiste ne dépasse jamais ce niveau. Personne ne prend toute la place.",
  "notches from the floor to the ceiling": "Les crans, du plancher au plafond",
  "floor {n}": "Plancher {n}",
  "ceiling {n}": "Plafond {n}",
  "each “less often” moves an artist one notch left, each “more often” one notch right, between the floor and the ceiling":
    "Chaque « moins souvent » fait reculer l'artiste d'un cran, chaque « plus souvent » le fait avancer d'un cran, entre le plancher et le plafond.",

  // 3 · familiarity
  "familiarity": "Familiarité",
  "how well forkstify thinks you know an artist": "À quel point forkstify estime que vous connaissez un artiste",
  "Plays it takes to half-know an artist": "Écoutes nécessaires pour connaître un artiste à moitié",
  "After this many plays, forkstify considers you know an artist halfway. Later plays still count, less and less.":
    "Après ce nombre d'écoutes, forkstify considère que vous connaissez l'artiste à moitié. Les écoutes suivantes comptent encore, mais de moins en moins.",
  "How fast old plays are forgotten": "En combien de temps les anciennes écoutes s'effacent",
  "A play this many days old counts half as much as one from today. 182.5 days is six months.":
    "Une écoute de cet âge (en jours) compte moitié moins qu'une écoute du jour. 182,5 jours = six mois.",
  "familiarity rises with plays and reaches one half at {n} plays": "La familiarité augmente avec les écoutes et atteint la moitié à {n} écoutes.",
  "familiarity, by number of plays still counted": "Familiarité selon le nombre d'écoutes prises en compte",
  "a play counts for half after {n} days": "Une écoute ne compte plus que pour moitié au bout de {n} jours.",
  "1 year": "1 an",
  "2 years": "2 ans",
  "what one play still counts for, as it ages": "Le poids d'une écoute à mesure qu'elle vieillit",

  // 4 · the draw
  "the draw": "Le tirage",
  "which of an artist's tracks get picked": "Quels titres d'un artiste sont choisis",
  "for 1 top, a draw weighs…": "Pour 1 titre phare, les chances sont de…",
  "liked is read at comfort {comfort}, the one set at the top of the window": "La valeur « liké » est celle du confort {comfort}, réglé en haut de la fenêtre.",
  "for 1 top track, a liked track weighs {liked} and a discography track {tail}":
    "Pour 1 titre phare, un titre liké compte pour {liked} et un autre titre de la discographie pour {tail}.",
  "top": "Titre phare",
  "liked": "liké",
  "discography": "Discographie",
  "An artist's top tracks": "Les titres phares d'un artiste",
  "The reference: the two below are read against it.": "La référence, à laquelle se comparent les deux réglages suivants.",
  "Tracks you liked": "Les titres que vous avez likés",
  "How many times more likely than a top. Two values: one for comfort 5 (cocoon), one for comfort 0 (exploration). In between, it slides from one to the other.":
    "Combien de fois plus de chances qu'un titre phare. Deux valeurs : l'une au confort 5 (cocon), l'autre au confort 0 (exploration), avec une transition progressive entre les deux.",
  "The rest of the discography": "Le reste de la discographie",
  "The chances of any other track, the deep cuts. 0.25 means four times less likely than a top.":
    "Les chances de tous les autres titres, les moins connus. 0,25 = quatre fois moins de chances qu'un titre phare.",

  // 5 · the journey
  "the journey": "Le parcours",
  "how the branches read where you have been": "Comment les branches tiennent compte du chemin parcouru",
  "How far back “stay in the universe” looks": "Jusqu'où « dans l'univers du parcours » remonte",
  "That branch looks at the artists you just went through. One played this many artists ago counts half as much as the latest.":
    "Cette branche s'appuie sur les derniers artistes du parcours. Celui écouté il y a ce nombre d'artistes compte moitié moins que le dernier.",
  "How many favourites “your regulars” picks from": "Parmi combien de favoris « Un classique pour vous » choisit",
  "That branch offers two artists, drawn among the ones you know best. A bigger group means more variety.":
    "Cette suggestion propose deux artistes, tirés parmi ceux que vous connaissez le mieux. Plus le groupe est grand, plus le choix est varié.",
  "How often artists to discover come up": "Fréquence des artistes à découvrir",
  "Artists to discover are the cards you have neither added nor excluded, the shared catalog's new ones among them. Their chances are multiplied by this: ×1 like any other, ×0.5 half as often, ×0 never. Two values: comfort 5 (cocoon) and comfort 0 (exploration).":
    "Les artistes à découvrir sont ceux que vous n'avez ni ajoutés ni exclus, dont les nouveautés du catalogue partagé. Leurs chances sont multipliées par ce nombre : ×1 comme les autres, ×0,5 deux fois moins souvent, ×0 jamais. Deux valeurs : confort 5 (cocon) et confort 0 (exploration).",

  // 6 · the home
  "the home|engine": "L'accueil",
  "where the five doors look": "Où les cinq suggestions vont chercher",
  "From how familiar an artist counts as known well": "Familiarité à partir de laquelle un artiste est bien connu",
  "“Far from your habits” counts its links from the artists you know at least this well, from 0 (never heard) to 1 (your closest).":
    "« Hors de vos habitudes » part des artistes que vous connaissez au moins à ce niveau, de 0 (jamais écouté) à 1 (vos plus familiers).",
  "Under how familiar an artist is little known": "Familiarité en dessous de laquelle un artiste est peu connu",
  "“Far from your habits” only proposes artists you know less than this. 0.2 keeps the barely heard and the never played.":
    "« Hors de vos habitudes » ne propose que des artistes moins familiers que ce niveau. À 0,2, il garde les artistes à peine ou jamais écoutés.",
  "How many links away “far from your habits” looks": "Jusqu'à combien de liens « Hors de vos habitudes » va chercher",
  "The door proposes an artist at most this many links from one you know well. 1 keeps only the ones tied straight to them.":
    "Cette suggestion propose un artiste situé au plus à ce nombre de liens d'un artiste que vous connaissez bien. À 1, seuls ses voisins directs.",
  "How long an added artist stays new": "Combien de temps un artiste ajouté reste nouveau",
  "“New in my catalog” proposes the artists you added in the last this many days.":
    "« Récemment ajouté » propose les artistes ajoutés depuis ce nombre de jours.",

  // 7 · the journey by album
  "the journey by album": "Le parcours par album",
  "a whole album, then three albums to choose from": "Un album en entier, puis trois albums au choix",
  "How much of an album makes it listened": "À partir de quelle part un album compte comme écouté",
  "An album counts as listened to whole once this share of its tracks played to their end: 0.6 is six tracks of ten. Its listens make it more familiar, and step it back for a while.":
    "Un album compte comme écouté en entier quand cette part de ses titres a été jouée jusqu'au bout (0,6 = six titres sur dix). Ses écoutes le rendent plus familier et le mettent en retrait un moment.",
  "What an album heard today keeps": "Chances conservées par un album écouté aujourd'hui",
  "An album listened to today keeps this share of its chances at the next forks, then gets the rest back. 0 would hide it for a while; 1 would not step it back at all.":
    "Un album écouté aujourd'hui garde cette part de ses chances aux choix suivants, puis retrouve le reste. À 0, il disparaît un moment ; à 1, il n'est pas mis en retrait.",
  "How fast an album heard comes back": "En combien de temps un album écouté revient",
  "After this many days, an album listened to whole has half of what it lost back.":
    "Au bout de ce nombre de jours, un album écouté en entier a regagné la moitié de ce qu'il avait perdu.",
  "How much more a liked album comes up": "Combien un album liké revient plus souvent",
  "A liked album's chances at the fork are multiplied by this. ×1 changes nothing.":
    "Au moment du choix, les chances d'un album liké sont multipliées par ce nombre. ×1 ne change rien.",

  // 8 · the adventurous leap
  "the adventurous leap": "Les sauts",
  "jumping to an artist no card links to": "Sauter vers un artiste sans lien avec le parcours",
  "How alike two artists must sound for a leap": "Ressemblance minimale pour un saut",
  "forkstify scores how alike two artists sound, from 0 (nothing in common) to 1 (identical). Under this score it never leaps. Two values: comfort 5 and comfort 0.":
    "forkstify mesure la ressemblance de deux artistes, de 0 (rien en commun) à 1 (identiques). En dessous de ce score, il ne saute jamais. Deux valeurs : confort 5 et confort 0.",
  "How alike to leap with no genre in common": "Ressemblance suffisante pour sauter sans tag en commun",
  "Between the two scores, a leap is allowed only if the artists share a genre. Above this one, sounding alike is enough.":
    "Entre les deux scores, un saut n'est permis que si les artistes ont un tag en commun. Au-dessus de celui-ci, la ressemblance suffit.",
  "comfort used for the diagram": "Confort utilisé pour le schéma",
  "at comfort": "Au confort",
  "diagram at comfort {n}, {word}": "Schéma au confort {n} ({word})",
  "at comfort {n}: no leap under {low}, leap if a genre is shared up to {high}, free leap above":
    "Au confort {n} : pas de saut sous {low}, saut avec un tag en commun jusqu'à {high}, saut libre au-dessus.",
  "under {low} · no leap": "sous {low} · pas de saut",
  "{low} to {high} · leap if a genre is shared": "De {low} à {high} · saut avec un tag en commun",
  "above {high} · leap": "Au-dessus de {high} · saut libre",

  // 9 · Spotify
  "what is kept from Spotify, and for how long": "Ce qui est conservé de Spotify, et pour combien de temps",
  "How long a Spotify match is kept": "Durée de conservation des correspondances Spotify",
  "forkstify matches each artist's albums with Spotify, then does it again after this many days. Spotify's terms forbid keeping its content for good.":
    "forkstify retrouve les albums de chaque artiste sur Spotify, puis recommence au bout de ce nombre de jours. Les conditions de Spotify interdisent de conserver son contenu indéfiniment.",

  // 10 · legacy
  "legacy": "Anciens réglages",
  "under review · these may be withdrawn": "En réexamen · ces réglages pourraient disparaître",
  "Door weight": "Poids d'un point d'entrée",
  "A door's weight on its own. Doors were withdrawn from the card format.": "Le poids propre d'un point d'entrée. Les points d'entrée ont été retirés du format des fiches.",
  "Door bonus": "Bonus de point d'entrée",
  "What a door is multiplied by when the branch heads its way.": "Le multiplicateur d'un point d'entrée quand la branche va dans sa direction.",
  "Warm-up pause": "Pause de préchauffage",
  "The pause between two artists the background warm-up prepares. Sized for the old Web API.":
    "La pause entre deux artistes que prépare le préchauffage en arrière-plan. Dimensionnée pour l'ancienne Web API.",

  // the apply bar
  "1 not applied yet": "1 réglage non appliqué",
  "{n} not applied yet": "{n} réglages non appliqués",
  "discard": "Annuler les modifications",
  "fix the values in red to apply": "Corrigez les valeurs en rouge pour pouvoir appliquer",
  "applied, in force now": "Appliqué : les nouvelles valeurs sont en vigueur",
  "the numbers on this page are those in force": "Les valeurs affichées sont celles en vigueur",
  "apply": "Appliquer",
  "not applied: the file refused it": "Non appliqué : le fichier de configuration a été refusé",
  "listening to a patch": "Écouter un patch",
  "a journey through a patch's artists, a few others mixed in": "Un parcours parmi les artistes d'un patch, avec quelques autres glissés en route",
  "How often an artist from outside the patch comes in": "Fréquence des artistes hors du patch",
  "In every branch of a journey framed by a patch, each artist's place goes to one from outside it with this chance: 0.1 is one place in ten. Never more than half. Two values: comfort 5 (cocoon) and comfort 0 (exploration).": "Dans chaque branche d'un parcours limité à un patch, chaque place peut revenir à un artiste hors du patch avec cette probabilité (0,1 = une place sur dix), jamais plus de la moitié. Deux valeurs : confort 5 (cocon) et confort 0 (exploration).",
  "How far from the patch it may be": "Distance maximale au patch",
  "An artist from outside is at most this many links from the patch artist just before it. 1 keeps only the ones tied straight to it.": "Un artiste hors du patch est au plus à ce nombre de liens de l'artiste du patch qui le précède. À 1, seuls ses voisins directs.",
  "0 to 0.5": "de 0 à 0,5",
};
