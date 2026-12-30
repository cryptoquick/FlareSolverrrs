//! FlareSolverr 3.5.2 JSON protocol types.
//! SPDX-License-Identifier: Unlicense

mod dto;
mod messages;
mod validate;

pub use dto::{
    ChallengeResolution, ChallengeResolutionResult, Cookie, HealthResponse, HttpErrorBody,
    IndexResponse, Proxy, V1Request, V1Response,
};
pub use messages::*;
pub use validate::{
    body_has_proxy, check_url_scheme, hostname_from_url, merge_env_proxy, url_scheme,
    url_scheme_allowed,
};
