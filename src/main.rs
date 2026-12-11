mod ui_handler;
mod data_handler;

use yew::prelude::*;

fn main() {
    yew::Renderer::<ui_handler::App>::new().render();
}