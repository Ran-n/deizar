/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:53:24.009970
+ Revised: 	2026/12/22 20:14:42.918302
*/

//! The UI test switch. A test that starts the real app sets `DEIZAR_TEST_DRIVER` (see `lifecycle`) to a
//! spec, `now=<RFC 3339>;zone=<IANA zone>;region=<code>`, which fixes the clock, the computer's time zone
//! and Windows' region, so the first start and every clock on the screen read the same on every run. The
//! window is then cloaked unless `DEIZAR_SHOW_TEST_WINDOW` is `1`. Debug builds only: a release build
//! ignores the spec and keeps the system's clock and window.

use std::sync::Arc;

use deizar_clock::FixedClock;
use deizar_ui_home::Surroundings;
use jiff::Timestamp;
use jiff::tz::TimeZone;

use crate::lifecycle::TEST_DRIVER_VAR;

/// Set to `1` to see the window of a test run (`tests/desktop/harness.rs`); otherwise it stays cloaked.
pub const SHOW_WINDOW_VAR: &str = "DEIZAR_SHOW_TEST_WINDOW";

/// What a test spec fixes for the run.
#[derive(Debug, PartialEq, Eq)]
pub struct World {
    pub now: Timestamp,
    pub zone: String,
    pub region: String,
}

impl World {
    /// Reads a spec: `key=value` pairs joined by `;`, each key once, all three required.
    pub fn parse(spec: &str) -> Result<Self, String> {
        let (mut now, mut zone, mut region) = (None, None, None);
        for part in spec.split(';').filter(|part| !part.is_empty()) {
            let (key, value) = part.split_once('=').ok_or_else(|| format!("not key=value: {part:?}"))?;
            let slot = match key {
                "now" => {
                    now = Some(value.parse::<Timestamp>().map_err(|error| format!("now: {error}"))?);
                    continue;
                }
                "zone" => &mut zone,
                "region" => &mut region,
                other => return Err(format!("unknown key {other:?} in the test spec")),
            };
            if slot.replace(value.to_owned()).is_some() {
                return Err(format!("{key} is given twice in the test spec"));
            }
        }
        let missing = |key: &str| format!("the test spec has no {key}");
        Ok(Self {
            now: now.ok_or_else(|| missing("now"))?,
            zone: zone.ok_or_else(|| missing("zone"))?,
            region: region.ok_or_else(|| missing("region"))?,
        })
    }
}

/// Whether a test driver started this run: the switch is set, and this is a debug build (a release build
/// never reads it).
pub fn driven() -> bool {
    cfg!(debug_assertions) && std::env::var_os(TEST_DRIVER_VAR).is_some_and(|value| !value.is_empty())
}

/// The fixed world the driver's switch gives: `Ok(None)` when the run isn't driven, or when the switch is a
/// bare value (such as `1`) with no `=`, which keeps the system's clock and zone.
pub fn spec() -> Result<Option<World>, String> {
    if !driven() {
        return Ok(None);
    }
    let text = std::env::var(TEST_DRIVER_VAR).map_err(|error| format!("{TEST_DRIVER_VAR}: {error}"))?;
    if !text.contains('=') {
        return Ok(None);
    }
    World::parse(&text).map(Some)
}

/// The clock, zone and region the system gave, or the ones the run's spec fixes instead.
pub fn surroundings(system: Surroundings) -> Result<Surroundings, String> {
    match spec()? {
        None => Ok(system),
        Some(world) => {
            let local = TimeZone::get(&world.zone).map_err(|error| format!("zone {}: {error}", world.zone))?;
            Ok(Surroundings { clock: Arc::new(FixedClock::new(world.now)), local, region: Some(world.region) })
        }
    }
}

/// Whether this run's window must stay cloaked: a test driver started it and it wasn't asked to show.
pub fn cloaks_window() -> bool {
    driven() && std::env::var(SHOW_WINDOW_VAR).as_deref() != Ok("1")
}

#[cfg(test)]
mod tests {
    use super::World;

    #[test]
    fn a_spec_reads_its_three_keys() {
        let world = World::parse("now=2026-07-14T15:00:00Z;zone=America/New_York;region=US").unwrap();
        assert_eq!(world.zone, "America/New_York");
        assert_eq!(world.region, "US");
        assert_eq!(world.now.to_string(), "2026-07-14T15:00:00Z");
    }

    #[test]
    fn a_bad_spec_is_refused_with_its_fault() {
        assert!(World::parse("now=2026-07-14T15:00:00Z;zone=UTC").unwrap_err().contains("region"));
        assert!(World::parse("now=soon;zone=UTC;region=US").unwrap_err().starts_with("now:"));
        assert!(World::parse("now=2026-07-14T15:00:00Z;zone=UTC;region=US;page=home").unwrap_err().contains("page"));
        assert!(World::parse("zone=UTC;zone=UTC").unwrap_err().contains("twice"));
        assert!(World::parse("UTC").unwrap_err().contains("key=value"));
    }
}
