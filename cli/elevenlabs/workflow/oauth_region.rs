//! Where `auth login` signs in: the data-residency region's own web app and
//! API, not the global ones the generated `main.rs` declares.
//!
//! Each isolated region (EU, India, Singapore) is a separate environment with
//! its own accounts, so a sign-in on elevenlabs.io yields a token the region's
//! API does not know. The generated flow hard-codes the global hosts and the
//! framework gives a login flow no say over them at run time, so `main.rs`
//! passes its flow through [`regional_login`], which swaps the hosts and keeps
//! everything else (client, scopes, paths) as generated.
//!
//! The region is picked the way [`super::residency`] picks the API host:
//! `--base-url` > `ELEVENLABS_BASE_URL` (the real environment, never a
//! `.env`) > the stored residency. Only a base URL that is exactly a region's
//! API host moves the sign-in: the developer types a password on that page, so
//! an arbitrary `--base-url` must never choose it.

use std::ffi::OsString;

use fern_cli_sdk::auth::PkceLoginFlow;

use super::onboard::auth::{sign_in_config, SignIn};
use super::settings;

const BASE_URL_FLAG: &str = "--base-url";
const BASE_URL_ENV: &str = "ELEVENLABS_BASE_URL";

/// The sign-in's four addresses in one environment.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Endpoints {
    pub authorize_url: String,
    pub token_url: String,
    pub success_url: String,
    pub error_url: String,
}

impl Endpoints {
    /// The ones the generated `main.rs` declares.
    fn global(config: &SignIn) -> Self {
        Self {
            authorize_url: config.authorize_url.clone(),
            token_url: config.token_url.clone(),
            success_url: config.success_url.clone(),
            error_url: config.error_url.clone(),
        }
    }
}

/// `residency` as the stored setting spells it, when it is an isolated region.
/// `us` and `global` share the global accounts and sign-in.
fn isolated(residency: &str) -> Option<&'static str> {
    settings::RESIDENCY_VALUES
        .iter()
        .copied()
        .find(|known| *known == residency && known.ends_with("-residency"))
}

/// The isolated region whose API host `base_url` is, and nothing else: not a
/// proxy in front of it, not another scheme or port.
fn isolated_for_base_url(base_url: &str) -> Option<&'static str> {
    let origin = reqwest::Url::parse(base_url.trim())
        .ok()?
        .origin()
        .ascii_serialization();
    settings::RESIDENCY_VALUES
        .iter()
        .copied()
        .filter_map(isolated)
        .find(|residency| settings::base_url_for(residency) == origin)
}

/// The web app of an isolated region, where its accounts sign in.
pub(super) fn web_origin(residency: &str) -> Option<String> {
    let region = isolated(residency)?.strip_suffix("-residency")?;
    Some(format!("https://{region}.residency.elevenlabs.io"))
}

/// `url` moved to `origin`, path and query kept.
fn on_origin(url: &str, origin: &str) -> Option<String> {
    let parsed = reqwest::Url::parse(url).ok()?;
    let query = parsed.query().map(|q| format!("?{q}")).unwrap_or_default();
    Some(format!("{origin}{}{query}", parsed.path()))
}

/// The sign-in for `residency`: its region's, or the global one as generated.
pub(super) fn endpoints_for(residency: &str, config: &SignIn) -> Endpoints {
    regional(residency, config).unwrap_or_else(|| Endpoints::global(config))
}

fn regional(residency: &str, config: &SignIn) -> Option<Endpoints> {
    let web = web_origin(residency)?;
    let api = settings::base_url_for(isolated(residency)?);
    Some(Endpoints {
        authorize_url: on_origin(&config.authorize_url, &web)?,
        token_url: on_origin(&config.token_url, api)?,
        success_url: on_origin(&config.success_url, &web)?,
        error_url: on_origin(&config.error_url, &web)?,
    })
}

/// The isolated region this run signs in to, if any. An explicit base URL
/// decides alone: one that is not a region's API host means the global sign-in,
/// whatever residency is stored.
fn startup_residency(
    argv: &[OsString],
    env_base_url: Option<&str>,
    stored: &str,
) -> Option<&'static str> {
    let explicit = flag_value(argv, BASE_URL_FLAG)
        .or_else(|| env_base_url.map(str::to_owned))
        .filter(|v| !v.trim().is_empty());
    match explicit {
        Some(base_url) => isolated_for_base_url(&base_url),
        None => isolated(stored),
    }
}

/// The value of `--flag v` or `--flag=v` before any `--`.
fn flag_value(argv: &[OsString], flag: &str) -> Option<String> {
    let args: Vec<String> = argv
        .iter()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .take_while(|a| a != "--")
        .collect();
    let prefix = format!("{flag}=");
    args.iter().enumerate().find_map(|(i, a)| {
        if a == flag {
            args.get(i + 1).cloned()
        } else {
            a.strip_prefix(&prefix).map(str::to_owned)
        }
    })
}

/// Point the generated login flow at the region this run uses. Called from
/// `main.rs` while the app is built, so before `CliApp::run` parses anything:
/// the flag is read from argv here for that reason.
pub(super) fn regional_login(flow: PkceLoginFlow) -> PkceLoginFlow {
    let argv: Vec<OsString> = std::env::args_os().collect();
    let env_base_url = std::env::var(BASE_URL_ENV).ok();
    let stored = settings::read_residency();
    let Some(residency) = startup_residency(&argv, env_base_url.as_deref(), &stored) else {
        return flow;
    };
    // A `main.rs` this can't read is caught by onboard's own test of the same parse.
    let Some(endpoints) = sign_in_config()
        .ok()
        .and_then(|config| regional(residency, config))
    else {
        return flow;
    };
    flow.authorization_url(endpoints.authorize_url)
        .token_url(endpoints.token_url)
        .success_redirect_url(endpoints.success_url)
        .error_redirect_url(endpoints.error_url)
}

/// Which accounts a residency signs in with: its own region's, or the global ones.
pub(super) fn sign_in_environment(residency: &str) -> &'static str {
    isolated(residency).unwrap_or(settings::DEFAULT_RESIDENCY)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(args: &[&str]) -> Vec<OsString> {
        std::iter::once("elevenlabs")
            .chain(args.iter().copied())
            .map(OsString::from)
            .collect()
    }

    fn generated() -> &'static SignIn {
        sign_in_config().expect("main.rs declares the sign-in")
    }

    #[test]
    fn each_isolated_region_signs_in_on_its_own_hosts() {
        for region in ["eu", "in", "sg"] {
            let e = endpoints_for(&format!("{region}-residency"), generated());
            assert_eq!(
                e,
                Endpoints {
                    authorize_url: format!(
                        "https://{region}.residency.elevenlabs.io/app/oauth/authorize"
                    ),
                    token_url: format!(
                        "https://api.{region}.residency.elevenlabs.io/v1/oauth/token"
                    ),
                    success_url: format!(
                        "https://{region}.residency.elevenlabs.io/app/oauth/cli/success"
                    ),
                    error_url: format!(
                        "https://{region}.residency.elevenlabs.io/app/oauth/cli/error"
                    ),
                }
            );
        }
    }

    #[test]
    fn global_us_and_unknown_settings_keep_the_generated_sign_in() {
        let global = Endpoints::global(generated());
        for residency in ["global", "us", "eu", "euu-residency", ""] {
            assert_eq!(endpoints_for(residency, generated()), global, "{residency}");
        }
    }

    #[test]
    fn the_stored_residency_picks_the_region_when_nothing_is_explicit() {
        assert_eq!(
            startup_residency(&argv(&["auth", "login"]), None, "eu-residency"),
            Some("eu-residency")
        );
        assert_eq!(
            startup_residency(&argv(&["auth", "login"]), None, "global"),
            None
        );
        // An empty env value counts as unset, as it does for the API host.
        assert_eq!(
            startup_residency(&argv(&["auth", "login"]), Some("  "), "sg-residency"),
            Some("sg-residency")
        );
    }

    #[test]
    fn an_explicit_base_url_decides_alone() {
        let eu = "https://api.eu.residency.elevenlabs.io";
        // The flag, in both spellings, with nothing stored.
        assert_eq!(
            startup_residency(&argv(&["auth", "login", "--base-url", eu]), None, "global"),
            Some("eu-residency")
        );
        assert_eq!(
            startup_residency(
                &argv(&[&format!("--base-url={eu}/"), "auth", "login"]),
                None,
                "global"
            ),
            Some("eu-residency")
        );
        // The flag beats the environment, which beats the stored setting.
        assert_eq!(
            startup_residency(
                &argv(&["auth", "login", "--base-url", eu]),
                Some("https://api.in.residency.elevenlabs.io"),
                "sg-residency"
            ),
            Some("eu-residency")
        );
        assert_eq!(
            startup_residency(
                &argv(&["auth", "login"]),
                Some("https://api.in.residency.elevenlabs.io"),
                "sg-residency"
            ),
            Some("in-residency")
        );
        // The global API, explicitly: the global sign-in, whatever is stored.
        assert_eq!(
            startup_residency(
                &argv(&["auth", "login", "--base-url", "https://api.elevenlabs.io"]),
                None,
                "eu-residency"
            ),
            None
        );
    }

    #[test]
    fn only_a_regions_own_api_host_moves_the_sign_in() {
        for base_url in [
            "https://api.eu.residency.elevenlabs.io.evil.test",
            "https://evil.test/api.eu.residency.elevenlabs.io",
            "http://api.eu.residency.elevenlabs.io",
            "https://api.eu.residency.elevenlabs.io:8443",
            "https://eu.residency.elevenlabs.io",
            "http://localhost:8000",
            "not a url",
        ] {
            assert_eq!(isolated_for_base_url(base_url), None, "{base_url}");
        }
    }

    #[test]
    fn a_flag_after_the_separator_is_not_read() {
        assert_eq!(
            startup_residency(
                &argv(&[
                    "auth",
                    "login",
                    "--",
                    "--base-url",
                    "https://api.eu.residency.elevenlabs.io"
                ]),
                None,
                "global"
            ),
            None
        );
    }

    #[test]
    fn us_and_global_share_one_sign_in() {
        assert_eq!(sign_in_environment("us"), sign_in_environment("global"));
        assert_ne!(
            sign_in_environment("eu-residency"),
            sign_in_environment("global")
        );
        assert_ne!(
            sign_in_environment("eu-residency"),
            sign_in_environment("in-residency")
        );
    }
}
