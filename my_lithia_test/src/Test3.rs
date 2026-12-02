use lithia::{
    flush,
    node,
    DerivedNode,
    SourceNode,
};

async fn fetch_message() -> String {
    reqwest::get("https://httpbin.org/uuid")
        .await
        .unwrap()
        .text()
        .await
        .unwrap()
}

// Todo Write a main function to complete task 3