use std::collections::HashSet;

use serde::{Deserialize, Deserializer, Serialize};
use serde_with::{OneOrMany, serde_as};
use strum::{EnumIs, EnumString};
use url::Url;

/// Event names used by Basalt server hooks.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, EnumString)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
#[non_exhaustive]
pub enum EventKind {
    OnComplete,
    OnPause,
    OnUnpause,
    OnTestEvaluation,
    OnSubmissionEvaluation,
    OnTeamKick,
    OnTeamBan,
    OnAnnouncement,
    OnCheckIn,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize, EnumIs)]
#[serde(untagged, deny_unknown_fields)]
pub enum Webhook {
    All(Url),
    Granular {
        endpoint: Url,
        /// Unknown names are skipped with a warning. An empty set matches no events.
        #[serde(deserialize_with = "deserialize_event_kinds")]
        events: HashSet<EventKind>,
    },
    AllStructured {
        endpoint: Url,
    },
}

impl Webhook {
    /// Returns whether this webhook subscribes to the given event.
    pub fn has_event(&self, event: EventKind) -> bool {
        match self {
            Self::All(_) | Self::AllStructured { .. } => true,
            Self::Granular { events, .. } => events.contains(&event),
        }
    }

    /// Returns the destination URL for this webhook.
    pub fn endpoint(&self) -> &Url {
        match self {
            Self::All(endpoint)
            | Self::AllStructured { endpoint }
            | Self::Granular { endpoint, .. } => endpoint,
        }
    }
}

fn deserialize_event_kinds<'de, D>(deserializer: D) -> Result<HashSet<EventKind>, D::Error>
where
    D: Deserializer<'de>,
{
    let names = Vec::<String>::deserialize(deserializer)?;
    let mut events = HashSet::new();
    for name in names {
        match name.parse() {
            Ok(event) => {
                events.insert(event);
            }
            Err(_) => log::warn!("Ignoring unknown webhook event kind {name:?}"),
        }
    }
    Ok(events)
}

/// Contains information for all things related to programmability and
/// external integrations in Basalt.
#[serde_as]
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Integrations {
    /// Paths to files that will be executed on server events
    #[serde(default, skip, alias = "event_handler")]
    #[deprecated(since = "1.1.0", note = "Deprecated in favor of webhooks")]
    pub event_handlers: (),
    #[serde_as(as = "OneOrMany<_>")]
    #[serde(default, alias = "webhook")]
    pub webhooks: Vec<Webhook>,
}
