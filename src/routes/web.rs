use laravel::prelude::*;

use crate::http::handlers::{rustwire_preview, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/rustwire-preview", rustwire_preview::show);
    route.get("/rustwire-preview/fragment", rustwire_preview::fragment);

    route.fallback(async || laravel::abort(404));
}
