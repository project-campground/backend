pub fn routes() -> Vec<rocket::Route> {
    merge_routes!(
        actor::routes(),
        bonfire::routes(),
        campsite::routes(),
        invite::routes(),
        member::routes(),
        // message::routes(),
        repo::routes(),
        permission::routes(),
        profile::routes(),
        role::routes(),
        tent::routes()
    )
}

mod actor;
mod bonfire;
mod campsite;
mod invite;
mod member;
mod repo;
// mod message;
mod permission;
mod profile;
mod role;
mod tent;
