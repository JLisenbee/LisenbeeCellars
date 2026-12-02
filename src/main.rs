use rusqlite;
fn main() {
    let connection = rusqlite::Connection::open("assets/db.sql").unwrap();
    println!("All Done!")
}

fn build_recipe_db(connection: rusqlite::Connection) {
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
}