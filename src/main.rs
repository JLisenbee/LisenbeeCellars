use rusqlite;

struct Grain {

}
struct HopAddition {

}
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
    init_structs_from_sql()
}

fn init_structs_from_sql() {
    let connection = rusqlite::Connection::open("assets/db.sql").unwrap();

    // Get recipes from the db
    connection.execute("SELECT * FROM recipes",());
}

fn build_recipe_db() {

    let connection = rusqlite::Connection::open("assets/db.sql").unwrap();

    connection.execute(
        "CREATE TABLE recipes (
            recipe_id   INTEGER NOT NULL,
            name        TEXT NOT NULL,
            style       TEXT NOT NULL,
            guest_recipe BOOLEAN NOT NULL DEFAULT 0,
            flavor_text  TEXT NOT NULL,
            PRIMARY KEY (recipe_id)
        );",
        (),
    );

    connection.execute(
        "CREATE TABLE brews (
            recipe_id    INTEGER NOT NULL,
            brew_id      INTEGER NOT NULL,
            brew_date    DATE NOT NULL,
            abv_target   REAL NOT NULL,
            abv_actual   REAL NOT NULL,
            ibu_target   REAL NOT NULL,
            ibu_actual   REAL NOT NULL,
            og_target    REAL NOT NULL,
            og_actual    REAL NOT NULL,
            fg_target    REAL NOT NULL,
            fg_actual    REAL NOT NULL,
            yeast        TEXT NOT NULL,
            mash_temp    REAL NOT NULL,
            PRIMARY KEY (recipe_id, brew_id),
            FOREIGN KEY(recipe_id) REFERENCES recipes(recipe_id)
        );",
        (),
    );

    connection.execute(
        "CREATE TABLE grains (
            recipe_id    INTEGER NOT NULL,
            brew_id      INTEGER NOT NULL,
            grain_name   TEXT NOT NULL,
            percent      REAL NOT NULL,
            FOREIGN KEY(recipe_id) REFERENCES brews(recipe_id),
            FOREIGN KEY(brew_id) REFERENCES brews(brew_id)
        );",
        (),
    );

    connection.execute(
        "CREATE TABLE hops (
            recipe_id    INTEGER NOT NULL,
            brew_id      INTEGER NOT NULL,
            hop_name     TEXT NOT NULL,
            time         REAL NOT NULL,
            amount       TEXT NOT NULL,
            FOREIGN KEY(recipe_id) REFERENCES brews(recipe_id),
            FOREIGN KEY(brew_id) REFERENCES brews(brew_id)
        );",
        (),
    );

    connection.close().unwrap();

}