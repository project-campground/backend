pub fn routes() -> Vec<rocket::Route> {
    routes![
        get_record::get_record,
        list_records::list_records,
        create_record::create_record,
        put_record::put_record,
        delete_record::delete_record
    ]
}

mod create_record;
mod delete_record;
mod get_record;
mod list_records;
mod put_record;
