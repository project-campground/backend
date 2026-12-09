pub fn routes() -> Vec<rocket::Route> {
    merge_routes!(
        actor::routes(),
        bonfire::routes(),
        campsite::routes(),
        invite::routes(),
        member::routes(),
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
mod permission;
mod profile;
mod repo;
mod role;
mod tent;

mod query;
