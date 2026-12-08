mod ui_handler;
mod data_handler;

use rusqlite;
use yew::prelude::*;

#[derive(Clone)]
struct Grain {
    recipe_id: i32,
    brew_id: i32,
    grain_name: String,
    percent: f32,
}
#[derive(Clone)]
struct HopAddition {
    recipe_id: i32,
    brew_id: i32,
    hop_name: String,
    time: f32,
    amount: String,
}
#[derive(Clone)]
struct Brew {
    recipe_id: i32,
    brew_id: i32,
    brew_date: String,
    abv_target: f32,
    abv_actual: f32,
    ibu_target: f32,
    ibu_actual: f32,
    og_target: f32,
    og_actual: f32,
    fg_target: f32,
    fg_actual: f32,
    yeast: String,
    mash_temp: f32,
    grain_bill: Vec<Grain>,
    hops: Vec<HopAddition>
}
struct Recipe {
    recipe_id: i32,
    name: String,
    style: String,
    guest_recipe: bool,
    flavor_text: String,
    brews: Vec<Brew>
}

fn main() {
    let (recipes, brews, grains, hops) = data_handler::init_structs_from_csv();

    yew::Renderer::<ui_handler::App>::new().render();
}