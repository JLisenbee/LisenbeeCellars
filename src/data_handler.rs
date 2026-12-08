use crate::{Brew, Grain, HopAddition, Recipe};
use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

pub fn init_structs_from_csv() -> (Vec<Recipe>, Vec<Brew>, Vec<Grain>, Vec<HopAddition>) {
    let mut recipe_vec: Vec<Recipe> = Vec::new();
    let mut brew_vec: Vec<Brew> = Vec::new();
    let mut grains_vec: Vec<Grain> = Vec::new();
    let mut hops_vec: Vec<HopAddition> = Vec::new();

    // Premake File Paths
    let recipe_path = Path::new("assets/recipes.csv");

    // Preopen all files
    let mut recipe_file = match File::open(&recipe_path) {
        Ok(recipe_file) => recipe_file,
        Err(why) => panic!("Failed to Open Recipes CSV: {}", why),
    };

    // Parse All Strings
    let mut recipe_file_as_string = String::new();
    match recipe_file.read_to_string(&mut recipe_file_as_string) {
        Ok(recipe_file_as_string) => recipe_file_as_string,
        Err(why) => panic!("Failed to Read CSV: {}", why),
    };

    // Form The Recipe structs with blank Brews vectors
    for recipe_line_ptr in recipe_file_as_string.split("\r\n") {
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

    println!("All Done!");


    // while let token = line_tokens.next() {
    //     let recipe_id: i32 = row.get(0).unwrap();
    //     let name: String = row.get(1).unwrap();
    //     let style: String = row.get(2).unwrap();
    //     let guest_recipe: bool = row.get(3).unwrap();
    //     let flavor_text: String = row.get(4).unwrap();
    //     let brews: Vec<Brew> = Vec::new();
    //     let recipe: Recipe = Recipe {
    //         recipe_id,
    //         name,
    //         style,
    //         guest_recipe,
    //         flavor_text,
    //         brews,
    //     };
    //     recipe_vec.push(recipe);
    // }
    //
    // // Form the Brew structs with blank
    // let mut stmt = connection.prepare(&brew_query).unwrap();
    // let mut output = stmt.query([]).unwrap();
    // while let Some(row) = output.next().unwrap() {
    //     let recipe_id: i32 = row.get(0).unwrap();
    //     let brew_id: i32 = row.get(1).unwrap();
    //     let brew_date: String = row.get(2).unwrap();
    //     let abv_target: f32 = row.get(3).unwrap();
    //     let abv_actual: f32 = row.get(4).unwrap();
    //     let ibu_target: f32 = row.get(5).unwrap();
    //     let ibu_actual: f32 = row.get(6).unwrap();
    //     let og_target: f32 = row.get(7).unwrap();
    //     let og_actual: f32 = row.get(8).unwrap();
    //     let fg_target: f32 = row.get(9).unwrap();
    //     let fg_actual: f32 = row.get(10).unwrap();
    //     let yeast: String = row.get(11).unwrap();
    //     let mash_temp: f32 = row.get(12).unwrap();
    //     let grain_bill: Vec<Grain> = Vec::new();
    //     let hops: Vec<HopAddition> = Vec::new();
    //     let brew: Brew = Brew {
    //         recipe_id,
    //         brew_id,
    //         brew_date,
    //         abv_target,
    //         abv_actual,
    //         ibu_target,
    //         ibu_actual,
    //         og_target,
    //         og_actual,
    //         fg_target,
    //         fg_actual,
    //         yeast,
    //         mash_temp,
    //         grain_bill,
    //         hops,
    //     };
    //     brew_vec.push(brew);
    // }
    //
    // // Fill out Grain set
    // let mut stmt = connection.prepare(&grains_query).unwrap();
    // let mut output = stmt.query([]).unwrap();
    // while let Some(row) = output.next().unwrap() {
    //     let recipe_id: i32 = row.get(0).unwrap();
    //     let brew_id: i32 = row.get(1).unwrap();
    //     let grain_name: String = row.get(2).unwrap();
    //     let percent: f32 = row.get(3).unwrap();
    //     let grain: Grain = Grain {
    //         recipe_id,
    //         brew_id,
    //         grain_name,
    //         percent,
    //     };
    //     grains_vec.push(grain);
    // }
    //
    // // Fill out Hop Addition set
    // let mut stmt = connection.prepare(&hops_query).unwrap();
    // let mut output = stmt.query([]).unwrap();
    // while let Some(row) = output.next().unwrap() {
    //     let recipe_id: i32 = row.get(0).unwrap();
    //     let brew_id: i32 = row.get(1).unwrap();
    //     let hop_name: String = row.get(2).unwrap();
    //     let time: f32 = row.get(3).unwrap();
    //     let amount: String = row.get(4).unwrap();
    //     let hop_addition: HopAddition = HopAddition {
    //         recipe_id,
    //         brew_id,
    //         hop_name,
    //         time,
    //         amount,
    //     };
    //     hops_vec.push(hop_addition);
    // }
    //
    // // Populate Brews "grain bill" and "hops" vectors with values
    // for i_brew in 0..brew_vec.len() {
    //     for i_grain in 0..grains_vec.len() {
    //         if brew_vec[i_brew].brew_id == grains_vec[i_grain].brew_id && brew_vec[i_brew].recipe_id == grains_vec[i_grain].recipe_id {
    //             brew_vec[i_brew].grain_bill.push(grains_vec[i_grain].clone())
    //         }
    //     }
    // }
    // for i_brew in 0..brew_vec.len() {
    //     for i_hop in 0..hops_vec.len() {
    //         if brew_vec[i_brew].brew_id == hops_vec[i_hop].brew_id  && brew_vec[i_brew].recipe_id == hops_vec[i_hop].recipe_id {
    //             brew_vec[i_brew].hops.push(hops_vec[i_hop].clone())
    //         }
    //     }
    // }
    //
    // // Populate Recipes "brews" vectors with brews
    // for i_recipe in 0..recipe_vec.len() {
    //     for i_brew in 0..brew_vec.len() {
    //         if brew_vec[i_brew].recipe_id == recipe_vec[i_recipe].recipe_id {
    //             recipe_vec[i_recipe].brews.push(brew_vec[i_brew].clone());
    //         }
    //     }
    // }

    // Return the results
    return (recipe_vec, brew_vec, grains_vec, hops_vec)
}