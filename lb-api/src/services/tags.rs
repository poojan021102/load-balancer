use poem_openapi::Tags;

#[derive(Tags)]
pub enum ApiTags {
    /// Operations related to server
    Server,
}
