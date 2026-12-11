use std::fs::File;
use std::io::prelude::*;
use std::path::Path;
use yew::Properties;

#[derive(Clone, PartialEq)]
pub struct Grain {
    pub(crate) recipe_id: i32,
    pub(crate) brew_id: i32,
    pub(crate) grain_name: String,
    pub(crate) percent: f64,
}
#[derive(Clone, PartialEq)]
pub struct HopAddition {
    pub(crate) recipe_id: i32,
    pub(crate) brew_id: i32,
    pub(crate) hop_name: String,
    pub(crate) time: f64,
    pub(crate) amount: String,
}
#[derive(Clone, PartialEq, Properties)]
pub struct Brew {
    pub(crate) recipe_id: i32,
    pub(crate) brew_id: i32,
    pub(crate) brew_date: String,
    pub(crate) abv_target: f64,
    pub(crate) abv_actual: f64,
    pub(crate) ibu_target: f64,
    pub(crate) ibu_actual: f64,
    pub(crate) og_target: f64,
    pub(crate) og_actual: f64,
    pub(crate) fg_target: f64,
    pub(crate) fg_actual: f64,
    pub(crate) yeast: String,
    pub(crate) mash_temp: f64,
    pub(crate) grain_bill: Vec<Grain>,
    pub(crate) hops: Vec<HopAddition>
}
#[derive(Clone, PartialEq)]
pub struct Recipe {
    pub(crate) recipe_id: i32,
    pub(crate) name: String,
    pub(crate) style: String,
    pub(crate) guest_recipe: bool,
    pub(crate) flavor_text: String,
    pub(crate) brews: Vec<Brew>
}

pub fn init_structs_from_csv() -> (Vec<Recipe>, Vec<Brew>, Vec<Grain>, Vec<HopAddition>) {
    let mut recipe_vec: Vec<Recipe> = Vec::new();
    let mut brew_vec: Vec<Brew> = Vec::new();
    let mut grains_vec: Vec<Grain> = Vec::new();
    let mut hops_vec: Vec<HopAddition> = Vec::new();

    // Preload files as strings
    let recipe_csv_as_str = include_str!("../assets/recipes.csv");
    let brew_csv_as_str = include_str!("../assets/brews.csv");
    let grain_csv_as_str = include_str!("../assets/grains.csv");
    let hop_csv_as_str = include_str!("../assets/hops.csv");

    // Form The Recipe structs with blank Brews vectors
    for recipe_line_ptr in recipe_csv_as_str.split("\r\n") {
        let tokens: Vec<&str> = recipe_line_ptr.split(";").collect();
        let recipe_id: i32 = tokens[0].parse().unwrap();
        let name: String = tokens[1].parse().unwrap();
        let style: String = tokens[2].parse().unwrap();
        let guest_recipe: bool = tokens[3].parse().unwrap();
        let flavor_text: String = tokens[4].parse().unwrap();
        let brews: Vec<Brew> = Vec::new();
        let recipe: Recipe = Recipe {
            recipe_id,
            name,
            style,
            guest_recipe,
            flavor_text,
            brews,
        };
        recipe_vec.push(recipe);
    }

    // Form The Brew structs with blank Grain and Hops vectors
    for brew_line_ptr in brew_csv_as_str.lines() {
        let tokens: Vec<&str> = brew_line_ptr.split(";").collect();
        let recipe_id: i32 = tokens[0].parse().unwrap();
        let brew_id: i32 = tokens[1].parse().unwrap();
        let brew_date: String = tokens[2].parse().unwrap();
        let abv_target: f64 = tokens[3].parse().unwrap();
        let abv_actual: f64 = tokens[4].parse().unwrap();
        let ibu_target: f64 = tokens[5].parse().unwrap();
        let ibu_actual: f64 = tokens[6].parse().unwrap();
        let og_target: f64 = tokens[7].parse().unwrap();
        let og_actual: f64 = tokens[8].parse().unwrap();
        let fg_target: f64 = tokens[9].parse().unwrap();
        let fg_actual: f64 = tokens[10].parse().unwrap();
        let yeast: String = tokens[11].parse().unwrap();
        let mash_temp: f64 = tokens[12].parse().unwrap();
        let grain_bill: Vec<Grain> = Vec::new();
        let hops: Vec<HopAddition> = Vec::new();
        let brew: Brew = Brew {
            recipe_id,
            brew_id,
            brew_date,
            abv_target,
            abv_actual,
            ibu_target,
            ibu_actual,
            og_target,
            og_actual,
            fg_target,
            fg_actual,
            yeast,
            mash_temp,
            grain_bill,
            hops,
        };
        brew_vec.push(brew);
    }

    // Form The Grain structs
    for grain_line_ptr in grain_csv_as_str.lines() {
        let tokens: Vec<&str> = grain_line_ptr.split(";").collect();
        let recipe_id: i32 = tokens[0].parse().unwrap();
        let brew_id: i32 = tokens[1].parse().unwrap();
        let grain_name: String = tokens[2].parse().unwrap();
        let percent: f64 = tokens[3].parse().unwrap();
        let grain: Grain = Grain {
            recipe_id,
            brew_id,
            grain_name,
            percent,
        };
        grains_vec.push(grain);
    }

    // Form The Hop structs
    for hop_line_ptr in hop_csv_as_str.lines() {
        let tokens: Vec<&str> = hop_line_ptr.split(";").collect();
        let recipe_id: i32 = tokens[0].parse().unwrap();
        let brew_id: i32 = tokens[1].parse().unwrap();
        let hop_name: String = tokens[2].parse().unwrap();
        let time: f64 = tokens[3].parse().unwrap();
        let amount: String = tokens[4].parse().unwrap();
        let hop_addition: HopAddition = HopAddition {
            recipe_id,
            brew_id,
            hop_name,
            time,
            amount,
        };
        hops_vec.push(hop_addition);
    }

    // Populate Brews "grain bill" and "hops" vectors with values
    for i_brew in 0..brew_vec.len() {
        for i_grain in 0..grains_vec.len() {
            if brew_vec[i_brew].brew_id == grains_vec[i_grain].brew_id && brew_vec[i_brew].recipe_id == grains_vec[i_grain].recipe_id {
                brew_vec[i_brew].grain_bill.push(grains_vec[i_grain].clone())
            }
        }
    }
    for i_brew in 0..brew_vec.len() {
        for i_hop in 0..hops_vec.len() {
            if brew_vec[i_brew].brew_id == hops_vec[i_hop].brew_id  && brew_vec[i_brew].recipe_id == hops_vec[i_hop].recipe_id {
                brew_vec[i_brew].hops.push(hops_vec[i_hop].clone())
            }
        }
    }

    // Populate Recipes "brews" vectors with brews
    for i_recipe in 0..recipe_vec.len() {
        for i_brew in 0..brew_vec.len() {
            if brew_vec[i_brew].recipe_id == recipe_vec[i_recipe].recipe_id {
                recipe_vec[i_recipe].brews.push(brew_vec[i_brew].clone());
            }
        }
    }

    // Return the results
    return (recipe_vec, brew_vec, grains_vec, hops_vec)
}