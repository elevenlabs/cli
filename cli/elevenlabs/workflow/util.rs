//! Small helpers shared across the custom command handlers: downcasting
//! the type-erased binding context and reading framework-global / string
//! args from a clap match.

use fern_cli_sdk::error::CliError;
use fern_cli_sdk::openapi::AppContext;

/// Downcast the type-erased handler context to the OpenAPI `AppContext`.
pub fn downcast_ctx(ctx: &dyn std::any::Any) -> Result<&AppContext, CliError> {
    ctx.downcast_ref::<AppContext>()
        .ok_or_else(|| CliError::Validation("binding context type mismatch".to_string()))
}

/// Read the framework's global `--dry-run` flag (declared `global(true)`),
/// defaulting to false if absent.
pub fn dry_run_flag(matches: &clap::ArgMatches) -> bool {
    matches
        .try_get_one::<bool>("dry-run")
        .ok()
        .flatten()
        .copied()
        .unwrap_or(false)
}

/// Read an optional string argument.
pub fn opt_string(matches: &clap::ArgMatches, id: &str) -> Option<String> {
    matches.get_one::<String>(id).cloned()
}

/// What a `pull` should do with one remote entity.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PullAction {
    Create,
    Update,
    Skip,
}

/// Decide a pull action from whether the entity is already tracked locally and
/// the `--update` / `--all` flags. Shared by the agents, tools, and tests pull
/// commands so they can't drift apart.
///
/// Default (neither flag): create new, skip existing — so a plain `pull` never
/// clobbers local edits. `--update`: existing only. `--all`: both.
pub fn plan_pull_action(exists_locally: bool, update: bool, all: bool) -> PullAction {
    match exists_locally {
        true if update || all => PullAction::Update,
        true => PullAction::Skip,
        false if update => PullAction::Skip,
        false => PullAction::Create,
    }
}

/// Render a Unix timestamp as `YYYY-MM-DD HH:MM UTC`.
pub fn format_utc(unix_secs: i64) -> String {
    let days = unix_secs.div_euclid(86_400);
    let secs = unix_secs.rem_euclid(86_400);
    // Civil date from a day count (Howard Hinnant's `civil_from_days`).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02} UTC",
        secs / 3_600,
        secs % 3_600 / 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_utc_renders_dates_across_leap_years() {
        assert_eq!(format_utc(0), "1970-01-01 00:00 UTC");
        assert_eq!(format_utc(951_782_400), "2000-02-29 00:00 UTC");
        assert_eq!(format_utc(1_709_251_199), "2024-02-29 23:59 UTC");
        assert_eq!(format_utc(1_735_689_600), "2025-01-01 00:00 UTC");
    }

    fn matches_from(args: &[&str]) -> clap::ArgMatches {
        clap::Command::new("test")
            .arg(
                clap::Arg::new("dry-run")
                    .long("dry-run")
                    .action(clap::ArgAction::SetTrue),
            )
            .arg(clap::Arg::new("agent").long("agent"))
            .get_matches_from(args)
    }

    #[test]
    fn dry_run_flag_reads_the_global_flag() {
        assert!(dry_run_flag(&matches_from(&["test", "--dry-run"])));
        assert!(!dry_run_flag(&matches_from(&["test"])));
    }

    #[test]
    fn dry_run_flag_defaults_false_when_the_arg_is_absent() {
        // Commands that never declare the flag must not panic.
        let m = clap::Command::new("test").get_matches_from(["test"]);
        assert!(!dry_run_flag(&m));
    }

    #[test]
    fn opt_string_reads_present_and_absent_values() {
        assert_eq!(
            opt_string(&matches_from(&["test", "--agent", "a_1"]), "agent"),
            Some("a_1".to_string())
        );
        assert_eq!(opt_string(&matches_from(&["test"]), "agent"), None);
    }

    #[test]
    fn default_pull_creates_new_and_skips_existing() {
        assert_eq!(plan_pull_action(false, false, false), PullAction::Create);
        assert_eq!(plan_pull_action(true, false, false), PullAction::Skip);
    }

    #[test]
    fn update_only_touches_existing() {
        assert_eq!(plan_pull_action(true, true, false), PullAction::Update);
        assert_eq!(plan_pull_action(false, true, false), PullAction::Skip);
    }

    #[test]
    fn all_covers_both() {
        assert_eq!(plan_pull_action(true, false, true), PullAction::Update);
        assert_eq!(plan_pull_action(false, false, true), PullAction::Create);
    }

    #[test]
    fn update_still_suppresses_new_items_when_combined_with_all() {
        // Matches v0: the new-item branch only checks `--update`, so passing
        // both flags still skips items that don't exist locally.
        assert_eq!(plan_pull_action(true, true, true), PullAction::Update);
        assert_eq!(plan_pull_action(false, true, true), PullAction::Skip);
    }
}
