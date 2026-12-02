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

#[lithia::main]
async fn main() {
    let node_a: SourceNode<String> =
        node!("".to_string());

    let _node_b: DerivedNode<()> =
        node!(|node_a| {
            println!("{}", *node_a.get());
        });

    let text = fetch_message().await;

    node_a.set(text);

    flush().await;
}