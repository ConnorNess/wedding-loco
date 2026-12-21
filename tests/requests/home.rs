use loco_rs::testing::prelude::*;
use wedding_loco::app::App;

#[tokio::test]
async fn can_get_home() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/").await;

        assert_eq!(res.status_code(), 200);
        res.assert_text("Hello, World!");
    })
    .await;
}
