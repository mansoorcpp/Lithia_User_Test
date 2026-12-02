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
    let label = Label::new(|data: &AppState, _env: &_| {
        format!("Count: {}", data.display_count)
    });

    let button = Button::new("Increment").on_click(move |_, data: &mut AppState, _| {
        // Todo set next to correct value.
        data.display_count = next
    });

    Flex::column()
        .with_child(label)
        .with_spacer(10.0)
        .with_child(button)
}

fn main() {
    // TODO: Instantiate SourceNode and set value of Initial

    let window = WindowDesc::new(build_ui(count))
        .title("Lithia Counter");

    AppLauncher::with_window(window)
        .launch(AppState {
            display_count: initial,
        })
        .unwrap();
}