import YAML from 'yaml'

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

async function csv_fetch(path) {
    const response = await fetch(path);
    if (response.ok) {
        console.log("Fetched csv at: (" + path + ") successfully!");
    }
    else {
        console.log("Failed to fetch recipes at: " + path);
    }
    return await response;
}

function csv_to_obj(input_data, Class){
    const csv_content = input_data.text()
    const rows = csv_content.split(/\r?\n/)

    arr = []
    for (let row = 0; row < rows.length; row++) {
        const values = rows[row].split(';')
        arr.push(new Class(values));
    }
    return arr
}

async function init () {
    const [recipesText, brewsText, grainsText, hopsText] = await Promise.all([
        csv_fetch("./assets/recipes.csv"),
        csv_fetch("./assets/brews.csv"),
        csv_fetch("./assets/grains.csv"),
        csv_fetch("./assets/hops.csv"),
    ]);

    recipes = csv_to_obj(recipesText, Recipe);
    brews = csv_to_obj(brewsText, Brew);
    grains = csv_to_obj(grainsText, Grain);
    hops = csv_to_obj(hopsText, HopAddition);

// Join Grains and Hops into Brews, and Brews into Recipes
    for (i = 0; i < grains.length; i++) {
        for (j = 0; j < brews.length; j++) {
            print()
        }
    }
    for (i = 0; i < hops.length; i++) {

    }

    for (i = 0; i < brews.length; i++) {

    }
}

init()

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