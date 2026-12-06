use std::future::Future;

use laravel::http::Request;
use laravel::inertia::{self, Props, RootPage, props};
use laravel::view::Html;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        page.view("portal::app").render()
    }

    fn share(&self, request: &Request) -> impl Future<Output = laravel::Result<Props>> + Send {
        let _ = request;
        async {
            Ok(props! {
                taxonomy => sin_core::canonical_taxonomies(),
            })
        }
    }
}
