use cynic::QueryBuilder;
use mosir_sdk_rs::generated::operations::{
    SearchPosts, SearchPostsVariables, SearchProfiles, SearchProfilesVariables,
};
use serde_json::json;

#[test]
fn search_operations_omit_unset_limits() {
    for limit in [None, Some(5)] {
        let posts = SearchPosts::build(SearchPostsVariables {
            cursor: None,
            filter: None,
            limit,
            query: "hello",
        });
        let profiles = SearchProfiles::build(SearchProfilesVariables {
            cursor: None,
            filter: None,
            limit,
            query: "hello",
        });
        for variables in [
            serde_json::to_value(posts.variables).unwrap(),
            serde_json::to_value(profiles.variables).unwrap(),
        ] {
            assert_eq!(
                variables.get("limit"),
                limit.map(|value| json!(value)).as_ref()
            );
        }
    }
}
