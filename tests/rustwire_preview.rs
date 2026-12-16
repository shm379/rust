use laravel::testing::prelude::*;

#[laravel::test]
async fn counter_page_and_fragment_are_rendered(app: Application) {
    app.get("/rustwire-preview")
        .await
        .assert_ok()
        .assert_see("HTML-first reactivity preview");
    app.get("/rustwire-preview/fragment?count=7")
        .await
        .assert_ok()
        .assert_see("7");
    app.get("/rustwire-preview/fragment?count=2147483647")
        .await
        .assert_ok()
        .assert_see("1000");
}
