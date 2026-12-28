pub fn routes() -> Vec<rocket::Route> {
    routes![
        get_permissions::get_permissions,
        update_permission::role::for_bonfire,
        update_permission::role::for_tent,
        update_permission::user::for_bonfire,
        update_permission::user::for_tent,
    ]
}

mod get_permissions;
mod update_permission;
