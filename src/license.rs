//! How this copy of escribo is licensed: the personal-or-commercial choice
//! made on first run, and the commercial trial's clock.
//!
//! Everything is kept locally in `license.json` beside settings.json. The
//! trial needs no account or email, so its start date is simply recorded
//! here the moment it is started.
//!
//! A commercial license is a signed key bought at escriboapp.com/buy/ and
//! pasted into the license dialog. Its signature is checked offline every time
//! (see license_key.rs), so editing license.json by hand unlocks nothing. Its
//! owner can also disable it to give the license to someone else, which
//! escribo learns by asking escriboapp.com (see license_check.rs).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Where "Buy a license" goes.
pub const PRICING_URL: &str = "https://escriboapp.com/buy/";
/// Whether commercial licenses can be bought yet. While false, the license
/// dialog says they are coming soon and offers no "Buy" or "Paste license
/// key"; the trial and the personal license work as normal.
pub const ON_SALE: bool = false;
/// How long the commercial trial lasts.
pub const TRIAL_DAYS: u64 = 30;
const DAY_SECS: u64 = 24 * 60 * 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Use {
    Personal,
    Commercial,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct License {
    /// The use chosen on first run, set only once it is committed to: the
    /// personal-use box ticked, or the trial started.
    pub choice: Option<Use>,
    /// When the personal-use confirmation was ticked (unix seconds).
    pub personal_confirmed_at: Option<u64>,
    /// When the commercial trial started (unix seconds). Kept when switching
    /// to personal use, so the trial cannot be restarted by switching back.
    pub trial_started_at: Option<u64>,
    /// A commercial license key, as pasted. Only counts if it verifies.
    pub key: Option<String>,
    /// The license id escriboapp.com last said is not valid. Kept so that
    /// restarting offline doesn't bring the license back; it only counts
    /// against the key with that id, and a later "valid" clears it.
    pub invalid_id: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Nothing chosen yet: the first-run choice must be shown.
    Unchosen,
    /// Free personal use, confirmed.
    Personal,
    /// A commercial trial with this many days left (at least 1).
    Trial { days_left: u64 },
    /// The commercial trial has run out.
    TrialEnded,
    /// A genuine key whose license is no longer valid: disabled by whoever
    /// bought it, usually to give the license to someone else.
    Disabled,
    /// A commercial license.
    Licensed,
}

impl Status {
    /// The label the title bar shows, if any.
    pub fn badge(self) -> Option<String> {
        match self {
            Status::Personal => Some("Personal use only".into()),
            Status::Trial { days_left } => {
                Some(format!("Trial · {days_left} day{} left", crate::settings::plural(days_left as usize)))
            }
            Status::TrialEnded => Some("Trial ended".into()),
            Status::Disabled => Some("License disabled".into()),
            Status::Unchosen | Status::Licensed => None,
        }
    }
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl License {
    pub fn status(&self, now: u64) -> Status {
        if let Some(id) = self.license_id() {
            return if self.invalid_id.as_ref() == Some(&id) { Status::Disabled } else { Status::Licensed };
        }
        match self.choice {
            Some(Use::Personal) if self.personal_confirmed_at.is_some() => Status::Personal,
            Some(Use::Commercial) => match self.trial_started_at {
                Some(start) => {
                    // A clock set backwards counts as no time gone by.
                    let days_used = now.saturating_sub(start) / DAY_SECS;
                    if days_used >= TRIAL_DAYS {
                        Status::TrialEnded
                    } else {
                        Status::Trial { days_left: TRIAL_DAYS - days_used }
                    }
                }
                None => Status::Unchosen,
            },
            _ => Status::Unchosen,
        }
    }

    /// The commercial key's details, if there is one and it is genuine.
    pub fn key_info(&self) -> Option<crate::license_key::KeyInfo> {
        self.key.as_deref().and_then(crate::license_key::verify)
    }

    /// The commercial key's license id, if there is one and it is genuine.
    pub fn license_id(&self) -> Option<String> {
        self.key_info().map(|k| k.license_id_hex())
    }

    /// Takes a key pasted from the clipboard (or anything holding one, such
    /// as a line of the purchase CSV). Returns false, changing nothing, when
    /// there is no genuine key in it.
    pub fn enter_key(&mut self, pasted: &str) -> bool {
        match crate::license_key::find_in(pasted).filter(|k| crate::license_key::verify(k).is_some()) {
            Some(key) => {
                self.key = Some(key);
                self.choice = Some(Use::Commercial);
                self.invalid_id = None;
                true
            }
            None => false,
        }
    }

    /// Records escriboapp.com's answer about a license id. Returns whether
    /// anything changed. An answer about a key since replaced is ignored.
    pub fn set_validity(&mut self, license_id: &str, valid: bool) -> bool {
        if self.license_id().as_deref() != Some(license_id) {
            return false;
        }
        let invalid_id = (!valid).then(|| license_id.to_string());
        let changed = self.invalid_id != invalid_id;
        self.invalid_id = invalid_id;
        changed
    }

    /// Switches to the free personal license. A disabled key is forgotten.
    pub fn choose_personal(&mut self, now: u64) {
        if self.status(now) == Status::Disabled {
            self.key = None;
            self.invalid_id = None;
        }
        self.choice = Some(Use::Personal);
        self.personal_confirmed_at = Some(now);
    }

    /// Starts the trial, or picks up the one already started: switching to
    /// personal use and back never resets the clock.
    pub fn start_trial(&mut self, now: u64) {
        self.choice = Some(Use::Commercial);
        self.trial_started_at.get_or_insert(now);
    }

    /// Whether a trial was ever started (so the button says "Resume").
    pub fn trial_used(&self) -> bool {
        self.trial_started_at.is_some()
    }

    /* --- Disk -------------------------------------------------------------- */

    pub fn path() -> Option<PathBuf> {
        crate::settings::Settings::path().map(|p| p.with_file_name("license.json"))
    }

    pub fn load() -> Self {
        Self::path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Writes through a temporary file, as settings.json is.
    pub fn save(&self) -> std::io::Result<()> {
        let Some(path) = Self::path() else {
            return Ok(());
        };
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.tmp");
        let text = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, &path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: u64 = 1_800_000_000;

    #[test]
    fn starts_unchosen() {
        assert_eq!(License::default().status(T0), Status::Unchosen);
    }

    #[test]
    fn personal_needs_the_confirmation() {
        let mut l = License { choice: Some(Use::Personal), ..Default::default() };
        assert_eq!(l.status(T0), Status::Unchosen);
        l.choose_personal(T0);
        assert_eq!(l.status(T0), Status::Personal);
        assert_eq!(l.status(T0).badge().as_deref(), Some("Personal use only"));
    }

    #[test]
    fn trial_counts_down_and_ends() {
        let mut l = License::default();
        l.start_trial(T0);
        assert_eq!(l.status(T0), Status::Trial { days_left: 30 });
        assert_eq!(l.status(T0 + DAY_SECS - 1), Status::Trial { days_left: 30 });
        assert_eq!(l.status(T0 + 29 * DAY_SECS), Status::Trial { days_left: 1 });
        assert_eq!(l.status(T0 + 29 * DAY_SECS).badge().as_deref(), Some("Trial · 1 day left"));
        assert_eq!(l.status(T0 + 30 * DAY_SECS), Status::TrialEnded);
        // A clock set back before the start is no time used.
        assert_eq!(l.status(T0 - 5 * DAY_SECS), Status::Trial { days_left: 30 });
    }

    #[test]
    fn switching_back_does_not_restart_the_trial() {
        let mut l = License::default();
        l.start_trial(T0);
        l.choose_personal(T0 + 40 * DAY_SECS);
        assert_eq!(l.status(T0 + 40 * DAY_SECS), Status::Personal);
        l.start_trial(T0 + 41 * DAY_SECS);
        assert_eq!(l.status(T0 + 41 * DAY_SECS), Status::TrialEnded);
        assert!(l.trial_used());
    }

    fn fixture_key() -> String {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/license-key.json")).unwrap();
        fixture["key"].as_str().unwrap().to_string()
    }

    #[test]
    fn a_genuine_key_wins() {
        let mut l = License::default();
        l.start_trial(T0);
        assert!(l.enter_key(&format!("license_key\n{},0123456789abcdef\n", fixture_key())));
        assert_eq!(l.key.as_deref(), Some(fixture_key().as_str()));
        assert_eq!(l.status(T0 + 90 * DAY_SECS), Status::Licensed);
        assert_eq!(l.status(T0).badge(), None);
    }

    #[test]
    fn a_disabled_license_locks_until_it_is_valid_again() {
        let mut l = License::default();
        assert!(l.enter_key(&fixture_key()));
        let id = l.license_id().unwrap();
        assert!(!l.set_validity(&id, true), "nothing changed");
        assert!(l.set_validity(&id, false));
        assert_eq!(l.status(T0), Status::Disabled);
        // Restarting doesn't forget it.
        let mut l: License = serde_json::from_str(&serde_json::to_string(&l).unwrap()).unwrap();
        assert_eq!(l.status(T0), Status::Disabled);
        assert!(l.set_validity(&id, true));
        assert_eq!(l.status(T0), Status::Licensed);
        // An answer about some other license changes nothing.
        assert!(!l.set_validity("ffffffffffffffff", false));
        assert_eq!(l.status(T0), Status::Licensed);
    }

    #[test]
    fn a_disabled_license_can_go_personal() {
        let mut l = License::default();
        l.enter_key(&fixture_key());
        l.set_validity(&l.license_id().unwrap(), false);
        l.choose_personal(T0);
        assert_eq!(l.status(T0), Status::Personal);
        l.start_trial(T0);
        assert_eq!(l.status(T0), Status::Trial { days_left: 30 });
    }

    #[test]
    fn a_made_up_key_is_refused() {
        let mut l = License::default();
        assert!(!l.enter_key("ESCRIBO-AAAAA-BBBBB"));
        assert!(!l.enter_key("hello"));
        assert_eq!(l.key, None);
        // Nor does a hand-edited license.json unlock anything.
        let l = License { key: Some("ABC".into()), ..Default::default() };
        assert_eq!(l.status(T0), Status::Unchosen);
    }

    #[test]
    fn round_trips_through_json() {
        let mut l = License::default();
        l.start_trial(T0);
        let text = serde_json::to_string(&l).unwrap();
        assert!(text.contains("\"choice\":\"commercial\""));
        assert!(text.contains("\"trialStartedAt\""));
        assert_eq!(serde_json::from_str::<License>(&text).unwrap(), l);
        // Unknown or missing fields never fail the load.
        assert_eq!(serde_json::from_str::<License>("{\"other\":1}").unwrap(), License::default());
    }
}
