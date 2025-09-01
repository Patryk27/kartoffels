use crate::TestContext;

#[tokio::test]
async fn help() {
    TestContext::new()
        .await
        .run_and_see("--help", "admin/help/stdout.txt")
        .await;
}
