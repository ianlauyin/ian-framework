pub mod bearer;
pub mod client_metadata;
pub mod cookie;
pub mod origin;

pub use bearer::bearer_token;
pub use client_metadata::cloudflare_client_ip;
pub use client_metadata::user_agent;
pub use cookie::has_set_cookie;
pub use cookie::read_cookie;
pub use origin::is_same_origin;
