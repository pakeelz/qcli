use dialoguer::{FuzzySelect, theme::ColorfulTheme};

use crate::{
    api::{
        find::{Data, Find},
        surah::Surah,
    },
    tui::tui_run,
};

mod find;
pub mod surah;

pub async fn get_all_surah() -> Find {
    let url = "https://equran.id/api/v2/surat";
    reqwest::get(url)
        .await
        .unwrap()
        .json::<Find>()
        .await
        .unwrap()
}

pub async fn handle_id(id: usize) -> Surah {
    let url = format!("https://equran.id/api/v2/surat/{}", id);
    reqwest::get(url).await.unwrap().json().await.unwrap()
}

pub async fn process(res: &Vec<Data>) {
    let selection = FuzzySelect::with_theme(&ColorfulTheme::default())
        .items(res)
        .with_prompt("Pilih Surah")
        .interact_opt()
        .unwrap();

    match selection {
        Some(id) => {
            let res = handle_id(id + 1).await;
            let terminal = &mut ratatui::init();
            tui_run(terminal, res.data).await;
            ratatui::restore();
        }
        None => println!("You didn't chose any"),
    }
}
