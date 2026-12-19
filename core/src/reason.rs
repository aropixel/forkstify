//! Why a branch, a queued track or a gap is there (0033 §4): a value, never
//! a sentence. The project's rule — any automatic decision explainable in
//! one sentence — is kept by each interface, which words the value: the
//! terminal in English, the desktop app in the profile's language.

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Reason {
    /// A link written in the catalog: its type (`member`, `scene`… or
    /// `mine`), its note, and the tags the two cards share — and the patch
    /// it comes from, by name, when one I applied laid it (0067, 11).
    Link {
        kind: String,
        note: Option<String>,
        shared_tags: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        patch: Option<String>,
    },
    /// A link from an earlier artist of the branch, not the last one.
    Via { artist: String, reason: Box<Reason> },
    /// Several artists of the branch link to it — `artists` of them.
    Backed { reason: Box<Reason>, artists: usize },
    /// No written link: a neighbour of the branch's centre in vector space,
    /// at this cosine, with the tags it shares.
    Close { score: f32, shared_tags: Vec<String> },
    /// Nothing nearer: a walk within the journey's universe.
    Universe,
    /// A journey framed by a patch (0073): an artist of the patch tied by
    /// nothing to the branch.
    InPatch,
    /// `fw <artist>`: a wander aimed at an artist, as asked.
    WanderTo { artist: String },
    /// `fw`: far from the journey, at this cosine.
    WanderFar { score: f32 },
    /// A gap: a link around `around` towards an artist with no card yet.
    Gap { kind: String, note: Option<String>, around: String },
    /// Inserted by hand (`ti`).
    Inserted,
    /// A journey by album (0063): another album of the artist that plays
    /// (`from` empty), or of an artist tied to it by `from`, with the
    /// link's type; liked, or days since it was last listened to whole
    /// (`None`: never).
    Album {
        from: Option<String>,
        kind: Option<String>,
        #[cfg_attr(feature = "ts", ts(type = "number | null"))]
        days: Option<i64>,
        liked: bool,
    },
}

impl Reason {
    /// A link of the graph, as opposed to the vector space: the type of the
    /// link it rests on, if any.
    pub fn kind(&self) -> Option<&str> {
        match self {
            Reason::Link { kind, .. } | Reason::Gap { kind, .. } => Some(kind),
            Reason::Via { reason, .. } | Reason::Backed { reason, .. } => reason.kind(),
            _ => None,
        }
    }

    /// Does it rest on the vector space rather than on a written link?
    pub fn is_vector(&self) -> bool {
        match self {
            Reason::Close { .. } => true,
            Reason::Via { reason, .. } | Reason::Backed { reason, .. } => reason.is_vector(),
            _ => false,
        }
    }
}
