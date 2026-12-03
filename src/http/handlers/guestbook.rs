use laravel::prelude::*;
use laravel::view::View;

use crate::guestbook;

pub async fn index() -> laravel::Result<View> {
    let entries = guestbook::all().await?;
    Ok(view("demo::guestbook", data! { entries => entries, limit => guestbook::LIMIT }))
}

#[laravel::input]
#[validate(anyone)]
pub struct StoreEntry {
    #[validate(required, min_length(2), max_length(40))]
    name: String,
    #[validate(required, min_length(3), max_length(280))]
    message: String,
}

pub async fn store(Valid(input): Valid<StoreEntry>) -> laravel::Result<Redirect> {
    guestbook::create(input.name.trim().to_owned(), input.message.trim().to_owned()).await?;
    Ok(Redirect::to("/guestbook").with("status", "Thanks, your entry is in the table."))
}
