pub fn routes() -> Vec<rocket::Route> {
    routes![
        get_tent::get_tent,
        get_tents::get_tents,
        create_tent::create_tent,
        update_tent::update_tent,
        move_tent::move_tent,
        delete_tent::delete_tent,
    ]
}

mod util;

mod create_tent;
mod delete_tent;
mod get_tent;
mod get_tents;
mod move_tent;
mod update_tent;
