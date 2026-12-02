use druid::{
    widget::{Button, Flex, Label},
    AppLauncher, Data, Widget, WindowDesc,
};
use lithia::{node, DerivedNode, SourceNode};

#[derive(Clone, Data)]
struct AppState {
    display_count: u32,
}

fn build_ui(count: SourceNode<u32>) -> impl Widget<AppState> {
    // Todo: Hint: Instantiate the DeriveNode
    let label = Label::new(|data: &AppState, _env: &_| {
        format!("Count: {}", data.display_count)
    });

    let button = Button::new("Increment").on_click(move |_, data: &mut AppState, _| {
        // Todo Figure out how to increment the counter and display double the value.
    });

    Flex::column()
        .with_child(label)
        .with_spacer(10.0)
        .with_child(button)
}

fn main() {
    // Todo Set SourceNode and Initial_Val

    let window = WindowDesc::new(build_ui(count))
        .title("Lithia Counter");

    AppLauncher::with_window(window)
        .launch(AppState {
            display_count: initial,
        })
        .unwrap();
}