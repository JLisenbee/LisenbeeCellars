mod ui_handler;
mod data_handler;

use yew::prelude::*;

fn main() {
    let (recipes, brews, grains, hops) = data_handler::init_structs_from_csv();

    yew::Renderer::<ui_handler::App>::new().render();
}