#[spacetimedb::table(accessor = chat_line, private)]
#[derive(Debug)]
pub struct ChatLine {
    #[primary_key]
    #[auto_inc]
    pub id: u32,
    #[index(btree)]
    pub table_id: u32,
    pub author: String,
    pub text: String,
    pub seat_id: u32,
}
