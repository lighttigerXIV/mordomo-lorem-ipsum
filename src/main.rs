use std::{env, path::PathBuf};

use lipsum::lipsum;
use mordomo_core::{
    communication::handle_plugin_messages,
    core::{Action, CopyText, Entry},
    settings::is_dark_theme,
};

#[tokio::main]
async fn main() {
    handle_plugin_messages(
        "lorem-ipsum",
        |message| {
            let text = message.search_text.trim();

            let amount = match text.parse::<usize>() {
                Ok(num) => num,
                Err(_) => 0,
            };

            println!("{amount}");

            if amount == 0 {
                return vec![];
            }

            return vec![
                Entry::new(format!("Get Lorem with {amount} words"))
                    .set_icon_path(get_icon("file", is_dark_theme().unwrap()))
                    .set_action(Action::CopyText(CopyText::new(lipsum(amount)))),
            ];
        },
        |_| {},
        |_| {},
    )
    .await
    .unwrap();
}

fn get_icon(name: &str, dark_mode: bool) -> PathBuf {
    let exe_path = env::current_exe().expect("Failed to get exe path");
    let path = exe_path.parent().expect("Failed to get parent");

    return if dark_mode {
        path.join(format!("icons/{}-darkmode.svg", &name))
    } else {
        path.join(format!("icons/{}.svg", &name))
    };
}
