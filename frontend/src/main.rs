use arelz_core::{build_url, Error, ENGINES};
use leptos::mount::mount_to_body;
use leptos::prelude::*;

fn main() {
    mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let (selected, set_selected) = signal(0usize);
    let (query, set_query) = signal(String::new());

    let placeholder = move || {
        let engine = ENGINES[selected.get()];
        if engine.needs_image_url {
            format!("Paste an image URL for {}", engine.name)
        } else {
            format!("Search with {}", engine.name)
        }
    };

    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        match build_url(selected.get(), &query.get()) {
            Ok(url) => {
                let _ = window().location().set_href(&url);
            }
            Err(Error::ImageUrlRequired) => {
                let _ = window().alert_with_message(&Error::ImageUrlRequired.to_string());
            }
            Err(_) => {}
        }
    };

    let engine_buttons = ENGINES
        .iter()
        .enumerate()
        .map(|(i, engine)| {
            view! {
                <button
                    type="button"
                    class:active=move || selected.get() == i
                    on:click=move |_| set_selected.set(i)
                >
                    {engine.name}
                </button>
            }
        })
        .collect_view();

    view! {
        <header>
            <div class="engines">{engine_buttons}</div>
            <form on:submit=on_submit>
                <button
                    type="button"
                    title="Back"
                    on:click=move |_| {
                        let _ = window().history().and_then(|h| h.back());
                    }
                >
                    "◀"
                </button>
                <button
                    type="button"
                    title="Forward"
                    on:click=move |_| {
                        let _ = window().history().and_then(|h| h.forward());
                    }
                >
                    "▶"
                </button>
                <button
                    type="button"
                    title="Reload"
                    on:click=move |_| {
                        let _ = window().location().reload();
                    }
                >
                    "⟳"
                </button>
                <input
                    type="text"
                    autocomplete="off"
                    placeholder=placeholder
                    prop:value=query
                    on:input=move |ev| set_query.set(event_target_value(&ev))
                />
                <button type="submit">"Go"</button>
            </form>
        </header>
        <main>"Pick an engine and search. Use the back button to return here."</main>
    }
}
