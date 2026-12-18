use google_cloud_storage::model::ListObjectsResponse;

use crate::gcp::storage::ObjectMetadata;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListObjectsQuery {
    pub prefix: Option<String>,
    pub delimiter: Option<String>,
    pub page_token: Option<String>,
    pub max_results: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectListPage {
    pub objects: Vec<ObjectMetadata>,
    pub prefixes: Vec<String>,
    pub next_page_token: Option<String>,
}

impl ObjectListPage {
    pub fn from_response(response: ListObjectsResponse) -> Self {
        Self {
            objects: response
                .objects
                .into_iter()
                .map(ObjectMetadata::from)
                .collect(),
            prefixes: response.prefixes,
            next_page_token: Some(response.next_page_token).filter(|token| !token.is_empty()),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use google_cloud_storage::model::Object;

    #[test]
    fn an_empty_page_token_means_the_last_page() {
        let last = ObjectListPage::from_response(ListObjectsResponse::new());
        assert_eq!(last.next_page_token, None);
        let more =
            ObjectListPage::from_response(ListObjectsResponse::new().set_next_page_token("next"));
        assert_eq!(more.next_page_token.as_deref(), Some("next"));
    }

    #[test]
    fn a_page_keeps_the_objects_and_the_prefixes() {
        let response = ListObjectsResponse::new()
            .set_objects([Object::new().set_name("a/b.txt").set_size(3)])
            .set_prefixes(["a/"]);
        let page = ObjectListPage::from_response(response);
        assert_eq!(page.prefixes, ["a/"]);
        assert_eq!(page.objects.len(), 1);
        assert_eq!(page.objects[0].name, "a/b.txt");
        assert_eq!(page.objects[0].size, 3);
    }
}
