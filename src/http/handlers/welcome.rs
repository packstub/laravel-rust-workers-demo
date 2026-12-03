use laravel::prelude::*;
use laravel::view::View;

pub async fn show() -> View {
    view(
        "demo::welcome",
        data! {
            version => laravel::VERSION,
            arch => std::env::consts::ARCH,
        },
    )
}
