use iced::widget::{Button, Container, Text, TextInput};
use iced::{Application, Settings, Theme, executor, run};

use crate::send_text::Response;

pub fn gui() -> iced::Result {
    Gui::run(Settings::default())
}
pub enum Gui {
    GetInput,
    FetchingResponse,
    ResponseFetched,
    Error,
}
#[derive(Debug, Clone)]
pub enum Message {
    FetchResponse,
    ResponseFetched(Result<Response, Error>),
}

impl Application for Gui {
    type Message = Message;
    type flags = ();
    type Theme = Theme;
    type Executor = executor::Default;
}
