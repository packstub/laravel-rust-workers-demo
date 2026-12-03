use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

pub async fn show(Params(name): Params<String>) -> View {
    view("demo::hello", data! { name => name })
}

#[laravel::input]
#[validate(anyone)]
pub struct StoreGreeting {
    #[validate(required, max_length(40))]
    name: String,
}

#[derive(Serialize)]
pub struct Greeting {
    message: String,
}

pub async fn store(Valid(input): Valid<StoreGreeting>) -> Json<Greeting> {
    Json(Greeting { message: format!("Hello, {}!", input.name) })
}
