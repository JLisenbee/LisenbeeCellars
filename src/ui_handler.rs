use card_rs::Variant;
use card_rs::yew::{Card, Content, Description, Footer, Header, Title};
use yew::{prelude::*, Properties};
use crate::data_handler;
use crate::data_handler::{Brew, Grain, HopAddition, Recipe};

#[derive(Properties, PartialEq)]
pub struct HopProps {
    hop: HopAddition
}
#[derive(Properties, PartialEq)]
pub struct GrainProps {
    grain: Grain
}
#[derive(Properties, PartialEq)]
pub struct BrewProps {
    brew: Brew
}
#[derive(Properties, PartialEq)]
pub struct RecipeProps {
    recipe: Recipe
}

#[function_component(CollapsableBrew)]
pub fn collapsable_brew(props: &BrewProps) -> Html {

    let brew = &props.brew;
    let date = AttrValue::from(format!("{}", brew.brew_date));
    let grain_bill = brew.grain_bill.clone();

    html! {
        <details>
            <summary>{ date }</summary>
            <h4>{"Grain Bill"}</h4>
            <ul>
                {
                    grain_bill.into_iter().map(|grain| {
                    let grain_fmt = format!("{}%\t{}", grain.percent, grain.grain_name);
                    html! {
                        <li>{grain_fmt}</li>
                        }
                    }).collect::<Html>()
                }
            </ul>
        </details>
    }
}

#[function_component(RecipeCard)]
pub fn recipe_card(props: &RecipeProps) -> Html {

    let recipe = &props.recipe;
    let name = AttrValue::from(format!("{}", recipe.name));
    let flavor_text = AttrValue::from(format!("{}", recipe.flavor_text));
    let brews = recipe.brews.clone();

    html! {
        <Card variant={Variant::Default}>
            <Header>
                <Title>{name}</Title>
                <Description>{flavor_text}</Description>
            </Header>
            <Content>
                {
                    brews.into_iter().map(|brew| {
                    let brew_date = AttrValue::from(format!("{}", brew.brew_date));
                    html! {
                        <CollapsableBrew brew={brew}/>
                            }
                    }).collect::<Html>()
                }
            </Content>
            <Footer>
            </Footer>
        </Card>
    }
}

#[component]
pub fn App() -> Html {
    // 0=recipes, 1=brews, 2=grains, 3=hops
    let data = use_state(data_handler::init_structs_from_csv);

    html! {
        <div>
            {
                data.0.iter().cloned().map(|recipe| html! {
                    <RecipeCard recipe={recipe} />
                }).collect::<Html>()
            }
        </div>
    }
}