import YAML from "https://esm.sh/yaml";

class Recipe {
    constructor(csv_row_input) {
        this.recipe_id = parseInt(csv_row_input[0], 10)
        this.name = csv_row_input[1]
        this.style = csv_row_input[2]
        this.is_guest = csv_row_input[3] === "true"
        this.flavor_text = csv_row_input[4]
        this.brews = []
    }
}

class Brew {
    constructor(csv_row_input) {
        this.recipe_id = parseInt(csv_row_input[0], 10)
        this.brew_id = parseInt(csv_row_input[1], 10)
        this.brew_date = csv_row_input[2]
        this.abv_target = parseFloat(csv_row_input[3])
        this.abv_actual = parseFloat(csv_row_input[4])
        this.ibu_target = parseInt(csv_row_input[5], 10)
        this.ibu_actual = parseInt(csv_row_input[6], 10)
        this.og_target = parseFloat(csv_row_input[7])
        this.og_actual = parseFloat(csv_row_input[8])
        this.fg_target = parseFloat(csv_row_input[9])
        this.fg_actual = parseFloat(csv_row_input[10])
        this.yeast = csv_row_input[11]
        this.mash_temp = parseFloat(csv_row_input[12])
        this.grain_bill = []
        this.hop_additions = []
    }
}

class Grain {
    constructor(csv_row_input) {
        this.recipe_id = parseInt(csv_row_input[0], 10)
        this.brew_id = parseInt(csv_row_input[1], 10)
        this.grain_name = csv_row_input[2]
        this.percent = parseFloat(csv_row_input[3])
    }
}

class HopAddition {
    constructor(csv_row_input) {
        this.recipe_id = parseInt(csv_row_input[0], 10)
        this.brew_id = parseInt(csv_row_input[1], 10)
        this.hop_name = csv_row_input[2]
        this.time_added = parseInt(csv_row_input[3], 10)
        this.amount = csv_row_input[4]
    }
}

async function fetch_yaml(path) {
    const response = await fetch(path);
    if (!response.ok) {
        throw new Error(`Failed to fetch YAML at: ${path} (${response.status})`);
    }
    return await response.text();
}

function yaml_to_html(yaml_input){

    const beers_container = document.getElementById("beer-list");
    for (let recipe_id = 0; recipe_id < yaml_input.recipes.length; recipe_id++) {
        const recipe = yaml_input.recipes[recipe_id]
        let recipe_div = document.createElement("div")
        recipe_div.id = recipe.name.replaceAll(" ", "").replace(/\p{P}/gu, "");
        let recipe_header = document.createElement("h2")
        recipe_header.textContent = recipe.name
        let recipe_style_def = document.createElement("p")
        let recipe_style_ital = document.createElement("i")
        recipe_style_ital.textContent = recipe.style
        recipe_style_def.appendChild(recipe_style_ital)
        let recipe_flavor_text = document.createElement("p")
        let recipe_flavor_text_ital = document.createElement("i")
        recipe_flavor_text_ital.textContent = recipe.flavor_text
        recipe_flavor_text.appendChild(recipe_flavor_text_ital)
        recipe_div.appendChild(recipe_header)
        recipe_div.appendChild(recipe_style_def)
        recipe_div.appendChild(recipe_flavor_text)
        for (let brew_id = 0; brew_id < recipe.brews.length; brew_id++) {
            let brew = recipe.brews[brew_id]
            let brew_div = document.createElement("div")
            brew_div.id = recipe.name.replaceAll(" ", "") + "_" + brew_id.toString(10)

            let brew_date = document.createElement("p")
            brew_date.textContent = "Brew Date: " + brew.date
            brew_div.appendChild(brew_date)

            let vitals_p = document.createElement("p")
            let vitals_table = document.createElement("table")
            let vitals_headers = document.createElement("tr")
            vitals_headers.innerHTML = "<td><i>Measure</i></td><td><i>Actual</i></td><td><i>Expected</i></td>"
            vitals_table.appendChild(vitals_headers)
            const vitals_list = [
                ["ABV", brew.abv[0], brew.abv[1]],
                ["IBU", brew.ibu[0], brew.ibu[1]],
                ["OG", brew.original_gravity[0], brew.original_gravity[1]],
                ["FG", brew.final_gravity[0], brew.final_gravity[1]],
            ]
            for (let v_id = 0; v_id < vitals_list.length; v_id++) {
                let vitals_row = document.createElement("tr")
                vitals_row.innerHTML = "<td>" + vitals_list[v_id][0] + "</td><td>" + vitals_list[v_id][1] + "</td><td>" + vitals_list[v_id][2] + "</td>"
                vitals_table.appendChild(vitals_row)
            }
            vitals_p.appendChild(vitals_table)
            brew_div.appendChild(vitals_p)

            // Grain Bill
            let grain_p = document.createElement("p")
            let grain_table = document.createElement("table")
            let grain_table_header = document.createElement("tr")
            grain_table_header.innerHTML = "<i>Grain Bill</i>"
            grain_table.appendChild(grain_table_header)

            for(let grain_id = 0; grain_id < brew.grain_bill.length; grain_id++) {
                let grain_row = document.createElement("tr")
                let grain_name = document.createElement("td")
                let grain_percent = document.createElement("td")
                grain_name.textContent = brew.grain_bill[grain_id][0]
                grain_percent.textContent = brew.grain_bill[grain_id][1] + "%"
                grain_row.appendChild(grain_name)
                grain_row.appendChild(grain_percent)
                grain_table.appendChild(grain_row)
            }
            grain_p.appendChild(grain_table)
            brew_div.appendChild(grain_p)

            // Hop Schedule
            let hop_p = document.createElement("p")
            let hop_table = document.createElement("table")
            let hop_table_header = document.createElement("tr")
            hop_table_header.innerHTML = "<i>Hop Schedule</i>"
            hop_table.appendChild(hop_table_header)

            for(let hop_id = 0; hop_id < brew.hops.length; hop_id++) {
                let hop_row = document.createElement("tr")
                let hop_name = document.createElement("td")
                let hop_time = document.createElement("td")
                let hop_amount = document.createElement("td")
                hop_name.textContent = brew.hops[hop_id][0]

                // If there's a Dry Hop, alter the duration postfix
                if (brew.hops[hop_id][2].includes("DH")) {
                    hop_time.textContent = "Dry Hop @ Day " + brew.hops[hop_id][1]
                    const [_, amt, g_gal] = brew.hops[hop_id][2].split(" ")
                    hop_amount.textContent = amt + " " + g_gal
                }
                else {
                    hop_time.textContent = brew.hops[hop_id][1] + " mins"
                    hop_amount.textContent = brew.hops[hop_id][2]
                }

                hop_row.appendChild(hop_name)
                hop_row.appendChild(hop_time)
                hop_row.appendChild(hop_amount)
                hop_table.appendChild(hop_row)
            }
            hop_p.appendChild(hop_table)
            brew_div.appendChild(hop_p)

            recipe_div.appendChild(brew_div)
        }
        beers_container.appendChild(recipe_div)
        beers_container.appendChild(document.createElement("hr"))
    }
}

async function init() {
    const [recipesYaml] = await Promise.all([
        fetch_yaml("./assets/recipes.yaml"),
    ]);

    const parsed = YAML.parse(recipesYaml);
    yaml_to_html(parsed)
}

init();

// const container = document.getElementById("beer-list")
// const beer_div = document.createElement("div")
// beer_div.id = fetch_result
// beer_div.textContent = fetch_result
// container.appendChild(beer_div)

// <div id="BeerName" class="beer_entry">
//         <h2 class="beer_title">[Beer Name]</h2>
//         <p><i>[Beer Style]</i></p>
//         <p><i>[abv_percent]% ABV, [ibu_num] IBU</i></p>
//         <h3>Recipe</h3>
//         <p>
//             OG: <b>[OG]</b> <br/>
//             FG: <b>[FG]</b>
//         </p>
//         <table>
//             <p>Grain Bill</p>
//             <tr>
//                 <td>[grain_percent]%</td>
//                 <td>[grain_name]</td>
//             </tr>
//             ...
//             <tr>
//                 <td colspan="2"><i>Mash for [mash_len] min @ [mash_temp]°F</i></td>
//             </tr>
//         </table>
//         <table>
//             <p>Hop Schedule</p>
//             <tr>
//                 <td>[Hop Name]</td>
//                 <td>[ibu_contrib] IBU</td>
//                 <td>[addition_mins] mins</td>
//             </tr>
//             ...
//             <tr>
//                 <td colspan="3"><i>[boil_len] min boil</i></td>
//             </tr>
//         </table>
//         <p>Yeast: <b>[Yeast Name]</b></p>
//     </div>
//
//     <hr/>