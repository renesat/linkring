extern crate linkring;
extern crate tokio;
extern crate url;
extern crate uuid;

use linkring::{BookmarkRequest, LinkdingClient};
use std::env;
use url::Url;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let base_url = Url::parse(&env::var("LINKDING_BASE_URL").expect("LINKDING_BASE_URL"))
        .expect("Uncrrect URL");
    let token = env::var("LINKDING_API_TOKEN").expect("LINKDING_BASE_URL");
    let client = LinkdingClient::new(base_url, token);

    println!("Add bookmark...");
    let b1 = client
        .create_bookmark(linkring::BookmarkRequest::new(
            Url::parse("https://github.com/sissbruecker/linkding").expect("Uncorrect URL"),
        ))
        .await
        .expect("Can't add bookmark");
    let b2 = client
        .create_bookmark(linkring::BookmarkRequest::new(
            Url::parse("https://news.ycombinator.com/").expect("Uncorrect URL"),
        ))
        .await
        .expect("Can't add bookmark");

    println!("Check bookmark...");
    let c2 = client
        .bookmark_check(b2.url.clone())
        .await
        .expect("Can't check URL");
    assert!(c2.bookmark == Some(b2.clone()));

    println!("Delete bookmark...");
    let c1 = client
        .bookmark_check(b1.url.clone())
        .await
        .expect("Can't check URL");
    let _ = client
        .delete_bookmark(c1.bookmark.clone().expect("Uncorrect bookmark check!").id)
        .await;
    let c1_del = client
        .bookmark_check(b1.url.clone())
        .await
        .expect("Can't check URL");
    assert!(c1_del.bookmark.is_none());
    assert!(c1.metadata == c1_del.metadata);
    assert!(c1.auto_tags == c1_del.auto_tags);

    println!("Archive bookmark...");
    assert!(!b2.is_archived);
    client
        .archive_bookmark(b2.id)
        .await
        .expect("Can't archive bookmark");
    let c2 = client
        .bookmark_check(b2.url.clone())
        .await
        .expect("Can't check URL");
    assert!(c2.bookmark.unwrap().is_archived);
    client
        .unarchive_bookmark(b2.id)
        .await
        .expect("Can't unarchive bookmark");
    let c2 = client
        .bookmark_check(b2.url.clone())
        .await
        .expect("Can't check URL");
    assert!(!c2.bookmark.unwrap().is_archived);

    println!("Update bookmark...");
    let new_title = format!("NEW_TITLE_{}", Uuid::new_v4());
    let b2_new = client
        .update_bookmark(
            b2.id,
            BookmarkRequest {
                title: Some(new_title.clone()),
                ..Default::default()
            },
        )
        .await
        .expect("Can't update bookmark");
    assert!(b2_new.title == Some(new_title));
    assert!(b2_new.title != b2.title);
}
