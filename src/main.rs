use iced::Element;
use iced::widget::{column, text, text_input};

#[derive(Default)]
struct State {
    content: String,
}

#[derive(Debug, Clone)]
enum Message {
    ContentChanged(String),
}

fn update(state: &mut State, message: Message) {
    match message {
        Message::ContentChanged(content) => {
            state.content = content;
        }
    }
}

fn view(state: &State) -> Element<'_, Message> {
    column![
        "日本語表示と日本語入力のテスト",
        text_input("入力してください", &state.content).on_input(Message::ContentChanged),
        text(&state.content)
    ]
    .into()
}

fn main() -> iced::Result {
    iced::run(update, view)
}
