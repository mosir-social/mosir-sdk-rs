mod schema {
    cynic::use_schema!("public.graphqls");
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetAccountProfileVariables<'a> {
    pub account_id: Option<&'a cynic::Id>,
    pub username: Option<&'a str>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetBlockedAccountsVariables<'a> {
    pub cursor: Option<&'a str>,
    pub limit: Option<i32>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetDiscussionsVariables<'a> {
    pub cursor: Option<&'a str>,
    pub limit: Option<i32>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetFeedPostsVariables<'a> {
    pub cursor: Option<&'a str>,
    pub limit: Option<i32>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetFollowedAccountsVariables<'a> {
    pub account_id: &'a cynic::Id,
    pub cursor: Option<&'a str>,
    pub limit: Option<i32>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetFollowedPostCollectionsVariables<'a> {
    pub cursor: Option<&'a str>,
    pub limit: Option<i32>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetFollowingAccountsVariables<'a> {
    pub account_id: &'a cynic::Id,
    pub cursor: Option<&'a str>,
    pub limit: Option<i32>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetFollowingPostsVariables<'a> {
    pub cursor: Option<&'a str>,
    pub limit: Option<i32>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetHistoryPostsVariables<'a> {
    pub cursor: Option<&'a str>,
    pub include_own_posts: Option<bool>,
    pub limit: Option<i32>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetLinkPreviewVariables<'a> {
    pub url: &'a str,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetMediaVariables<'a> {
    pub media_id: &'a cynic::Id,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetMutualFollowersVariables<'a> {
    pub account_id: &'a cynic::Id,
    pub cursor: Option<&'a str>,
    pub limit: Option<i32>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetMyPostCollectionsVariables<'a> {
    pub cursor: Option<&'a str>,
    pub limit: Option<i32>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetNotificationsVariables<'a> {
    pub cursor: Option<&'a str>,
    pub filter: Option<NotificationFilterInput>,
    pub limit: Option<i32>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetPopularPostsVariables<'a> {
    pub cursor: Option<&'a str>,
    pub language: Option<&'a str>,
    pub limit: Option<i32>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetPostVariables<'a> {
    pub post_id: &'a cynic::Id,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetPostCollectionVariables<'a> {
    pub id: &'a cynic::Id,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct SearchPostCollectionsVariables<'a> {
    pub cursor: Option<&'a str>,
    pub filter: Option<PostCollectionSearchFilterInput<'a>>,
    pub limit: Option<i32>,
    pub query: &'a str,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetPostCollectionsByAuthorVariables<'a> {
    #[cynic(rename = "authorID")]
    pub author_id: &'a cynic::Id,
    pub cursor: Option<&'a str>,
    pub limit: Option<i32>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetPostDraftVariables<'a> {
    pub id: &'a cynic::Id,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetPostDraftsVariables<'a> {
    pub cursor: Option<&'a str>,
    pub filter: Option<PostDraftFilterInput>,
    pub limit: Option<i32>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetPostDraftsCountVariables {
    pub filter: Option<PostDraftFilterInput>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetPostReactionDetailsVariables<'a> {
    pub cursor: Option<&'a str>,
    pub limit: Option<i32>,
    pub post_id: &'a cynic::Id,
    pub reaction_type: Option<ReactionTypeInput>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetPostReactionsVariables<'a> {
    pub first: Option<i32>,
    pub post_id: &'a cynic::Id,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetProfileTagByIdVariables<'a> {
    pub id: &'a cynic::Id,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetProfileTagProfilesVariables<'a> {
    pub cursor: Option<&'a str>,
    pub limit: Option<i32>,
    pub tag_id: &'a cynic::Id,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetReactedPostsVariables<'a> {
    pub cursor: Option<&'a str>,
    pub limit: Option<i32>,
    pub reaction_type: ReactionTypeInput,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetTopicFeedPostsVariables<'a> {
    pub cursor: Option<&'a str>,
    pub limit: Option<i32>,
    pub topic_id: &'a cynic::Id,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetTopicsVariables {
    pub limit: Option<i32>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetUserPostsVariables<'a> {
    pub account_id: &'a cynic::Id,
    pub cursor: Option<&'a str>,
    pub limit: Option<i32>,
    pub post_type: Option<PostType>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct GetUserReactionsVariables<'a> {
    pub cursor: Option<&'a str>,
    pub limit: Option<i32>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct ListProfileTagsVariables<'a> {
    pub cursor: Option<&'a str>,
    pub limit: Option<i32>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct SearchPostsVariables<'a> {
    pub cursor: Option<&'a str>,
    pub filter: Option<PostSearchFilterInput<'a>>,
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i32>,
    pub query: &'a str,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct SearchProfilesVariables<'a> {
    pub cursor: Option<&'a str>,
    pub filter: Option<ProfileSearchFilterInput<'a>>,
    #[cynic(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i32>,
    pub query: &'a str,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct SearchProfileTagsVariables<'a> {
    pub query: &'a str,
    pub limit: Option<i32>,
    pub cursor: Option<&'a str>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct MediaUpdatedVariables<'a> {
    pub media_id: &'a cynic::Id,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct PostCreatedByAuthorVariables<'a> {
    pub author_id: &'a cynic::Id,
    pub post_type: Option<PostType>,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct PostCreatedInCollectionVariables<'a> {
    #[cynic(rename = "postCollectionID")]
    pub post_collection_id: &'a cynic::Id,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct PostDeletedVariables<'a> {
    pub post_id: &'a cynic::Id,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct PostUpdatedVariables<'a> {
    pub post_id: &'a cynic::Id,
}

#[derive(cynic::QueryVariables, Debug)]
pub struct ReplyCreatedUnderRootPostVariables<'a> {
    pub root_post_id: &'a cynic::Id,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(
    graphql_type = "Subscription",
    variables = "ReplyCreatedUnderRootPostVariables"
)]
pub struct ReplyCreatedUnderRootPost {
    #[arguments(rootPostId: $root_post_id)]
    pub reply_created_under_root_post: PostFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Subscription", variables = "PostUpdatedVariables")]
pub struct PostUpdated {
    #[arguments(postId: $post_id)]
    pub post_updated: PostFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Subscription", variables = "PostDeletedVariables")]
pub struct PostDeleted {
    #[arguments(postId: $post_id)]
    pub post_deleted: cynic::Id,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(
    graphql_type = "Subscription",
    variables = "PostCreatedInCollectionVariables"
)]
pub struct PostCreatedInCollection {
    #[arguments(postCollectionID: $post_collection_id)]
    pub post_created_in_collection: PostFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(
    graphql_type = "Subscription",
    variables = "PostCreatedByAuthorVariables"
)]
pub struct PostCreatedByAuthor {
    #[arguments(authorId: $author_id, postType: $post_type)]
    pub post_created_by_author: PostFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Subscription")]
pub struct NotificationReceived {
    pub notification_received: NotificationFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Subscription", variables = "MediaUpdatedVariables")]
pub struct MediaUpdated {
    #[arguments(mediaId: $media_id)]
    pub media_updated: MediaStatus,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "SearchProfileTagsVariables")]
pub struct SearchProfileTags {
    #[arguments(query: $query, limit: $limit, cursor: $cursor)]
    pub search_profile_tags: ProfileTagConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "SearchProfilesVariables")]
pub struct SearchProfiles {
    #[arguments(cursor: $cursor, filter: $filter, limit: $limit, query: $query)]
    pub search_profiles: ProfileSearchPage,
}

#[derive(cynic::QueryFragment, Debug)]
pub struct ProfileSearchPage {
    pub profiles: Vec<ProfileSearchResult>,
    pub page_info: PageInfoFields,
}

#[derive(cynic::QueryFragment, Debug)]
pub struct ProfileSearchResult {
    pub profile: ProfileFields,
    pub relevance_score: Option<f64>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "SearchPostsVariables")]
pub struct SearchPosts {
    #[arguments(cursor: $cursor, filter: $filter, limit: $limit, query: $query)]
    pub search_posts: PostSearchPage,
}

#[derive(cynic::QueryFragment, Debug)]
pub struct PostSearchPage {
    pub posts: Vec<PostSearchResult>,
    pub page_info: PageInfoFields,
}

#[derive(cynic::QueryFragment, Debug)]
pub struct PostSearchResult {
    pub post: PostFields,
    pub relevance_score: Option<f64>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "ListProfileTagsVariables")]
pub struct ListProfileTags {
    #[arguments(cursor: $cursor, limit: $limit)]
    pub list_profile_tags: ProfileTagConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetUserReactionsVariables")]
pub struct GetUserReactions {
    #[arguments(cursor: $cursor, limit: $limit)]
    pub get_user_reactions: UserReactionsStatisticsConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetUserPostsVariables")]
pub struct GetUserPosts {
    #[arguments(accountId: $account_id, cursor: $cursor, limit: $limit, postType: $post_type)]
    pub get_user_posts: PostConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query")]
pub struct GetUnreadNotificationCount {
    pub get_unread_notification_count: i32,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetTopicsVariables")]
pub struct GetTopics {
    #[arguments(limit: $limit)]
    pub get_topics: Vec<TopicFields>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetTopicFeedPostsVariables")]
pub struct GetTopicFeedPosts {
    #[arguments(cursor: $cursor, limit: $limit, topicId: $topic_id)]
    pub get_topic_feed_posts: PostConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetReactedPostsVariables")]
pub struct GetReactedPosts {
    #[arguments(cursor: $cursor, limit: $limit, reactionType: $reaction_type)]
    pub get_reacted_posts: FeedPostConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetProfileTagProfilesVariables")]
pub struct GetProfileTagProfiles {
    #[arguments(cursor: $cursor, limit: $limit, tagId: $tag_id)]
    pub get_profile_tag_profiles: ProfileConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetProfileTagByIdVariables")]
pub struct GetProfileTagById {
    #[arguments(id: $id)]
    pub get_profile_tag_by_id: Option<ProfileTagFields>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetPostReactionsVariables")]
pub struct GetPostReactions {
    #[arguments(first: $first, postId: $post_id)]
    pub get_post_reactions: Option<PostReactionsConnectionFields>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetPostReactionDetailsVariables")]
pub struct GetPostReactionDetails {
    #[arguments(cursor: $cursor, limit: $limit, postId: $post_id, type: $reaction_type)]
    pub get_post_reaction_details: PostReactionDetailRecordConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetPostDraftsCountVariables")]
pub struct GetPostDraftsCount {
    #[arguments(filter: $filter)]
    pub get_post_drafts_count: i32,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetPostDraftsVariables")]
pub struct GetPostDrafts {
    #[arguments(cursor: $cursor, filter: $filter, limit: $limit)]
    pub get_post_drafts: PostDraftConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetPostDraftVariables")]
pub struct GetPostDraft {
    #[arguments(id: $id)]
    pub get_post_draft: Option<PostDraftFields>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(
    graphql_type = "Query",
    variables = "GetPostCollectionsByAuthorVariables"
)]
pub struct GetPostCollectionsByAuthor {
    #[arguments(authorID: $author_id, cursor: $cursor, limit: $limit)]
    pub get_post_collections_by_author: PostCollectionConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "SearchPostCollectionsVariables")]
pub struct SearchPostCollections {
    #[arguments(cursor: $cursor, filter: $filter, limit: $limit, query: $query)]
    pub search_post_collections: PostCollectionSearchPageFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetPostCollectionVariables")]
pub struct GetPostCollection {
    #[arguments(id: $id)]
    pub get_post_collection: Option<PostCollectionFields>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetPostVariables")]
pub struct GetPost {
    #[arguments(postId: $post_id)]
    pub get_post: Option<PostFields>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetPopularPostsVariables")]
pub struct GetPopularPosts {
    #[arguments(cursor: $cursor, language: $language, limit: $limit)]
    pub get_popular_posts: FeedPostConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetNotificationsVariables")]
pub struct GetNotifications {
    #[arguments(cursor: $cursor, filter: $filter, limit: $limit)]
    pub get_notifications: NotificationConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetMyPostCollectionsVariables")]
pub struct GetMyPostCollections {
    #[arguments(cursor: $cursor, limit: $limit)]
    pub get_my_post_collections: PostCollectionConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetMutualFollowersVariables")]
pub struct GetMutualFollowers {
    #[arguments(accountId: $account_id, cursor: $cursor, limit: $limit)]
    pub get_mutual_followers: ProfileConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetMediaVariables")]
pub struct GetMedia {
    #[arguments(mediaId: $media_id)]
    pub get_media: MediaMetadataFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetLinkPreviewVariables")]
pub struct GetLinkPreview {
    #[arguments(url: $url)]
    pub get_link_preview: Option<LinkPreviewFields>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetHistoryPostsVariables")]
pub struct GetHistoryPosts {
    #[arguments(cursor: $cursor, includeOwnPosts: $include_own_posts, limit: $limit)]
    pub get_history_posts: FeedPostConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetFollowingPostsVariables")]
pub struct GetFollowingPosts {
    #[arguments(cursor: $cursor, limit: $limit)]
    pub get_following_posts: FeedPostConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetFollowingAccountsVariables")]
pub struct GetFollowingAccounts {
    #[arguments(accountId: $account_id, cursor: $cursor, limit: $limit)]
    pub get_following_accounts: ProfileConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(
    graphql_type = "Query",
    variables = "GetFollowedPostCollectionsVariables"
)]
pub struct GetFollowedPostCollections {
    #[arguments(cursor: $cursor, limit: $limit)]
    pub get_followed_post_collections: PostCollectionConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetFollowedAccountsVariables")]
pub struct GetFollowedAccounts {
    #[arguments(accountId: $account_id, cursor: $cursor, limit: $limit)]
    pub get_followed_accounts: ProfileConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetFeedPostsVariables")]
pub struct GetFeedPosts {
    #[arguments(cursor: $cursor, limit: $limit)]
    pub get_feed_posts: FeedPostConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetDiscussionsVariables")]
pub struct GetDiscussions {
    #[arguments(cursor: $cursor, limit: $limit)]
    pub get_discussions: FeedPostConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query")]
pub struct GetCurrentProfile {
    pub get_current_profile: ProfileFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query")]
pub struct GetCurrentAccount {
    pub get_current_account: AccountFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetBlockedAccountsVariables")]
pub struct GetBlockedAccounts {
    #[arguments(cursor: $cursor, limit: $limit)]
    pub get_blocked_accounts: ProfileConnectionFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "GetAccountProfileVariables")]
pub struct GetAccountProfile {
    #[arguments(accountId: $account_id, username: $username)]
    pub get_account_profile: ProfileFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "PostDraftConnection")]
pub struct PostDraftConnectionFields {
    pub edges: Vec<PostDraftFields>,
    pub page_info: PageInfoFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "ProfileTagConnection")]
pub struct ProfileTagConnectionFields {
    pub edges: Vec<ProfileTagFields>,
    pub page_info: PageInfoFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "UserReactionsStatisticsConnection")]
pub struct UserReactionsStatisticsConnectionFields {
    pub page_info: PageInfoFields,
    pub reactions: Vec<UserReactionStatisticsFields>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "UserReactionStatistics")]
pub struct UserReactionStatisticsFields {
    pub count: i32,
    #[cynic(rename = "type")]
    pub type_: ReactionTypeFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "PostReactionDetailRecordConnection")]
pub struct PostReactionDetailRecordConnectionFields {
    pub page_info: PageInfoFields,
    pub reaction_records: Vec<ReactionDetailRecordFields>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "ReactionDetailRecord")]
pub struct ReactionDetailRecordFields {
    pub account_id: cynic::Id,
    pub created_at: DateTime,
    pub profile: Option<ProfileReferenceFields>,
    #[cynic(rename = "type")]
    pub type_: Option<ReactionTypeFields>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "NotificationConnection")]
pub struct NotificationConnectionFields {
    pub edges: Vec<NotificationFields>,
    pub page_info: PageInfoFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Notification")]
pub struct NotificationFields {
    pub id: cynic::Id,
    pub created_at: DateTime,
    pub is_read: bool,
    pub message: Option<String>,
    #[cynic(rename = "type")]
    pub type_: NotificationType,
    pub reaction_count: Option<i32>,
    pub reaction_variant_count: Option<i32>,
    pub is_multi_user_reaction: Option<bool>,
    #[cynic(rename = "relatedPostID")]
    pub related_post_id: Option<cynic::Id>,
    #[cynic(rename = "relatedPostCollectionID")]
    pub related_post_collection_id: Option<cynic::Id>,
    #[cynic(rename = "sourceProfileID")]
    pub source_profile_id: Option<cynic::Id>,
    #[cynic(rename = "targetProfileID")]
    pub target_profile_id: Option<cynic::Id>,
    pub reaction: Option<ReactionTypeFields>,
    pub related_post: Option<PostReferenceFields>,
    pub related_post_collection: Option<PostCollectionReferenceFields>,
    pub source_profile: Option<ProfileReferenceFields>,
    pub target_profile: Option<ProfileReferenceFields>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "PostCollectionConnection")]
pub struct PostCollectionConnectionFields {
    pub edges: Vec<PostCollectionFields>,
    pub page_info: PageInfoFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "ProfileConnection")]
pub struct ProfileConnectionFields {
    pub edges: Vec<ProfileFields>,
    pub page_info: PageInfoFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "PostConnection")]
pub struct PostConnectionFields {
    pub edges: Vec<PostFields>,
    pub page_info: PageInfoFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "FeedPostConnection")]
pub struct FeedPostConnectionFields {
    pub edges: Vec<FeedPostEdgeFields>,
    pub page_info: PageInfoFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "FeedPostEdge")]
pub struct FeedPostEdgeFields {
    pub id: cynic::Id,
    pub reposted_by: Option<ProfileReferenceFields>,
    pub post: PostFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Post")]
pub struct PostFields {
    pub id: cynic::Id,
    #[cynic(rename = "authorID")]
    pub author_id: cynic::Id,
    pub content: String,
    #[cynic(rename = "isAIContent")]
    pub is_aicontent: bool,
    pub created_at: DateTime,
    pub parent_post_id: Option<cynic::Id>,
    pub comment_count: i32,
    pub leaf_ancestor_ids: Vec<cynic::Id>,
    pub root_ancestor_ids: Vec<cynic::Id>,
    pub author: ProfileReferenceFields,
    pub attachment_ids: Vec<AttachmentIDFields>,
    pub attachments: Vec<AttachmentFields>,
    pub post_collections: Vec<PostCollectionReferenceFields>,
    pub post_operation_permission: PostOperationPermissionFields,
    pub post_options: PostOptionsFields,
    #[arguments(first: 20)]
    pub reactions: Option<PostReactionsConnectionFields>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "PostDraft")]
pub struct PostDraftFields {
    pub id: cynic::Id,
    pub created_at: DateTime,
    pub scheduled_at: Option<DateTime>,
    pub updated_at: DateTime,
    pub post_requests: Vec<MonoPostDraftFields>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "MonoPostDraft")]
pub struct MonoPostDraftFields {
    pub content: String,
    #[cynic(rename = "isAIContent")]
    pub is_aicontent: bool,
    pub attachment_ids: Vec<AttachmentIDFields>,
    pub attachments: Option<Vec<AttachmentFields>>,
    pub post_collection_ids: Vec<cynic::Id>,
    pub post_collections: Vec<PostCollectionReferenceFields>,
    pub post_options: Option<PostOptionsFields>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "PostCollectionSearchPage")]
pub struct PostCollectionSearchPageFields {
    pub post_collections: Vec<PostCollectionSearchResultFields>,
    pub page_info: PageInfoFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "PostCollectionSearchResult")]
pub struct PostCollectionSearchResultFields {
    pub post_collection: PostCollectionFields,
    pub relevance_score: Option<f64>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "PostCollection")]
pub struct PostCollectionFields {
    pub id: cynic::Id,
    #[cynic(rename = "authorID")]
    pub author_id: cynic::Id,
    #[cynic(rename = "coverMediaID")]
    pub cover_media_id: Option<cynic::Id>,
    pub created_at: DateTime,
    pub description: String,
    pub default_sorting_method: PostCollectionPostOrder,
    pub follow_level: FollowLevel,
    pub post_count: i32,
    pub title: String,
    pub updated_at: DateTime,
    pub author: Option<ProfileReferenceFields>,
    pub cover_media: Option<MediaMetadataFields>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Profile")]
pub struct ProfileFields {
    pub id: cynic::Id,
    pub username: String,
    pub display_name: Option<String>,
    pub bio: Option<String>,
    pub joined_at: DateTime,
    pub follower_count: i32,
    pub following_count: i32,
    pub prefer_interaction_type: PreferInteractionType,
    pub profile_emoji: String,
    pub profile_media_id: Option<cynic::Id>,
    pub viewer_id: Option<cynic::Id>,
    pub external: Option<ProfileExternalInfo>,
    pub blocking_status: Option<BlockStatusInfoFields>,
    pub pinned_post_collection_id: Option<cynic::Id>,
    pub pinned_post_collection: Option<PostCollectionReferenceFields>,
    pub profile_follow_status: Option<ProfileFollowStatusFields>,
    pub profile_media: Option<MediaMetadataFields>,
    pub tags: Vec<ProfileTagFields>,
}

#[derive(cynic::QueryFragment, Debug)]
pub struct ProfileExternalInfo {
    pub edges: Vec<ProfileExternalEdge>,
}

#[derive(cynic::QueryFragment, Debug)]
pub struct ProfileExternalEdge {
    #[cynic(rename = "type")]
    pub type_: ExternalProfileProvider,
    pub edge: ProfileExternalLink,
}

#[derive(cynic::QueryFragment, Debug)]
pub struct ProfileExternalLink {
    pub id: cynic::Id,
    pub provider: ExternalProfileProvider,
    pub handle: String,
    pub detail: ProfileExternalLinkDetail,
}

#[derive(cynic::QueryFragment, Debug)]
pub struct ProfileExternalLinkTwitchDetail {
    pub id: cynic::Id,
    pub provider: ExternalProfileProvider,
    pub handle: String,
    pub display_name: String,
    pub stream_status: Option<TwitchStreamStatus>,
}

#[derive(cynic::QueryFragment, Debug)]
pub struct TwitchStreamStatus {
    #[cynic(rename = "accountID")]
    pub account_id: cynic::Id,
    #[cynic(rename = "twitchUserID")]
    pub twitch_user_id: String,
    pub is_live: bool,
    pub title: String,
    pub game_name: Option<String>,
    pub started_at: Option<DateTime>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "ProfileTag")]
pub struct ProfileTagFields {
    pub id: cynic::Id,
    pub name: String,
    pub member_count: i32,
    #[cynic(rename = "AuthorID")]
    pub author_id: cynic::Id,
    #[cynic(rename = "Author")]
    pub author: ProfileReferenceFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Attachment")]
pub struct AttachmentFields {
    #[cynic(rename = "type")]
    pub type_: AttachmentType,
    pub link_preview: Option<LinkPreviewFields>,
    pub media: Option<MediaMetadataFields>,
    pub embedded_profile: Option<ProfileReferenceFields>,
    pub embedded_post: Option<PostReferenceFields>,
    pub embedded_collection: Option<PostCollectionReferenceFields>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "AttachmentID")]
pub struct AttachmentIDFields {
    #[cynic(rename = "type")]
    pub type_: AttachmentType,
    pub embedded_collection_id: Option<cynic::Id>,
    pub embedded_post_id: Option<cynic::Id>,
    pub embedded_profile_id: Option<cynic::Id>,
    pub link_url: Option<String>,
    pub media_id: Option<cynic::Id>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "PostCollection")]
pub struct PostCollectionReferenceFields {
    pub id: cynic::Id,
    #[cynic(rename = "authorID")]
    pub author_id: cynic::Id,
    #[cynic(rename = "coverMediaID")]
    pub cover_media_id: Option<cynic::Id>,
    pub created_at: DateTime,
    pub description: String,
    pub default_sorting_method: PostCollectionPostOrder,
    pub follow_level: FollowLevel,
    pub post_count: i32,
    pub title: String,
    pub updated_at: DateTime,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Post")]
pub struct PostReferenceFields {
    pub id: cynic::Id,
    #[cynic(rename = "authorID")]
    pub author_id: cynic::Id,
    pub content: String,
    #[cynic(rename = "isAIContent")]
    pub is_aicontent: bool,
    pub created_at: DateTime,
    pub parent_post_id: Option<cynic::Id>,
    pub comment_count: i32,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Profile")]
pub struct ProfileReferenceFields {
    pub id: cynic::Id,
    pub username: String,
    pub display_name: Option<String>,
    pub profile_emoji: String,
    pub profile_media_id: Option<cynic::Id>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Topic")]
pub struct TopicFields {
    pub id: cynic::Id,
    pub emoji: String,
    pub title: String,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "LinkPreview")]
pub struct LinkPreviewFields {
    #[cynic(rename = "Url")]
    pub url: String,
    pub canonical_url: Option<String>,
    pub resource_type: Option<LinkPreviewResourceType>,
    pub summary: Option<String>,
    pub thumbnail_url: Option<String>,
    pub title: Option<String>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "PostOptions")]
pub struct PostOptionsFields {
    pub comment_policy: PostCommentPolicy,
    pub copy_policy: PostCopyPolicy,
    pub reaction_policy: PostReactionPolicy,
    pub post_visibility: PostVisibilityFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "PostVisibility")]
pub struct PostVisibilityFields {
    pub policy: PostVisibilityPolicy,
    pub profile_tags: Vec<cynic::Id>,
    pub push_policy: PostPushPolicy,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "PostOperationPermission")]
pub struct PostOperationPermissionFields {
    pub can_comment: bool,
    pub can_react: bool,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "PostReactionsConnection")]
pub struct PostReactionsConnectionFields {
    pub post_id: cynic::Id,
    pub query_limit: i32,
    pub remaining_count: i32,
    pub viewer_id: Option<cynic::Id>,
    pub reactions: Vec<ReactionSummaryFields>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "ReactionSummary")]
pub struct ReactionSummaryFields {
    pub count: i32,
    pub is_reacted_by_viewer: bool,
    #[cynic(rename = "type")]
    pub type_: ReactionTypeFields,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "ReactionType")]
pub struct ReactionTypeFields {
    pub emoji_value: Option<Emoji>,
    pub native_value: Option<NativeReactionType>,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "ProfileFollowStatus")]
pub struct ProfileFollowStatusFields {
    pub following_level: FollowLevel,
    pub is_followed_by: bool,
    pub is_following: bool,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "BlockStatusInfo")]
pub struct BlockStatusInfoFields {
    pub block_status: BlockMode,
    pub is_blocked: bool,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "MediaMetadata")]
pub struct MediaMetadataFields {
    pub id: cynic::Id,
    #[cynic(rename = "accountID")]
    pub account_id: cynic::Id,
    pub aspect_ratio: Option<AspectRatioFields>,
    pub blur_hash: Option<String>,
    pub duration_ms: Option<i32>,
    pub files: Vec<MediaFileMetadataFields>,
    pub status: MediaStatus,
    #[cynic(rename = "type")]
    pub type_: MediaType,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "MediaFileMetadata")]
pub struct MediaFileMetadataFields {
    pub id: cynic::Id,
    pub media_id: cynic::Id,
    pub profile: MediaFileProfile,
    pub content_type: String,
    pub url: String,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "AspectRatio")]
pub struct AspectRatioFields {
    pub numerator: i32,
    pub denominator: i32,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Account")]
pub struct AccountFields {
    pub id: cynic::Id,
    pub username: String,
    pub email: String,
    pub created_at: DateTime,
    pub last_login: Option<DateTime>,
    pub status: Status,
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "PageInfo")]
pub struct PageInfoFields {
    pub end_cursor: Option<String>,
    pub has_next_page: bool,
    pub total_count: Option<i32>,
}

#[derive(cynic::InlineFragments, Debug)]
pub enum ProfileExternalLinkDetail {
    ProfileExternalLinkTwitchDetail(ProfileExternalLinkTwitchDetail),
    #[cynic(fallback)]
    Unknown,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum AttachmentType {
    Collection,
    Link,
    Media,
    Post,
    Profile,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum BlockMode {
    BiodirectionalBlock,
    Block,
    None,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum ExternalProfileProvider {
    Twitch,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum FollowLevel {
    Following,
    None,
    Notify,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum LinkPreviewResourceType {
    #[cynic(rename = "InstagramPost")]
    InstagramPost,
    Unknown,
    #[cynic(rename = "YouTubeShorts")]
    YouTubeShorts,
    #[cynic(rename = "YouTubeVideo")]
    YouTubeVideo,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum MediaFileProfile {
    AnimatedCompatible,
    AnimatedThumbnail,
    Compatible,
    Quality,
    Thumbnail,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum MediaStatus {
    Failed,
    Pending,
    Ready,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum MediaType {
    Audio,
    Image,
    Video,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum NativeReactionType {
    Bookmark,
    Like,
    Repost,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum NotificationType {
    Follow,
    Mention,
    NewPost,
    PostCollectionFollow,
    React,
    Reply,
    SystemUpdate,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum PostCollectionPostOrder {
    AuthorDefined,
    Latest,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum PostCommentPolicy {
    AllowAll,
    AllowFollowers,
    OnlyAuthor,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum PostCopyPolicy {
    Allow,
    Disallow,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum PostPushPolicy {
    Followers,
    Public,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum PostReactionPolicy {
    AllowAll,
    AllowFollowers,
    OnlyAuthor,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum PostType {
    Post,
    Reply,
    Repost,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum PostVisibilityPolicy {
    Followers,
    LoggedInOnly,
    MutualFollowers,
    Public,
    TagMembers,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum PreferInteractionType {
    Both,
    Comments,
    DoNotDisturb,
    None,
    Reactions,
}

#[derive(cynic::Enum, Clone, Copy, Debug)]
pub enum Status {
    Active,
    Deleted,
    Inactive,
    Suspended,
}

#[derive(cynic::InputObject, Debug)]
pub struct ProfileSearchFilterInput<'a> {
    #[cynic(rename = "followedByIDs")]
    pub followed_by_ids: Option<Vec<&'a cynic::Id>>,
    #[cynic(rename = "followingIDs")]
    pub following_ids: Option<Vec<&'a cynic::Id>>,
}

#[derive(cynic::InputObject, Debug)]
pub struct PostSearchFilterInput<'a> {
    #[cynic(rename = "authorID")]
    pub author_id: Option<&'a cynic::Id>,
    pub created_after: Option<DateTime>,
    pub created_before: Option<DateTime>,
    #[cynic(rename = "postCollectionIDs")]
    pub post_collection_ids: Option<Vec<&'a cynic::Id>>,
    #[cynic(rename = "type")]
    pub type_: Option<PostType>,
}

#[derive(cynic::InputObject, Debug)]
pub struct ReactionTypeInput {
    pub emoji_value: Option<Emoji>,
    pub native_value: Option<NativeReactionType>,
}

#[derive(cynic::InputObject, Debug)]
pub struct PostDraftFilterInput {
    pub is_scheduled: Option<bool>,
}

#[derive(cynic::InputObject, Debug)]
pub struct PostCollectionSearchFilterInput<'a> {
    #[cynic(rename = "authorID")]
    pub author_id: Option<&'a cynic::Id>,
}

#[derive(cynic::InputObject, Debug)]
pub struct NotificationFilterInput {
    pub read: Option<bool>,
    pub types: Option<Vec<NotificationType>>,
}

#[derive(cynic::Scalar, Debug, Clone)]
pub struct DateTime(pub String);

#[derive(cynic::Scalar, Debug, Clone)]
pub struct Emoji(pub String);
