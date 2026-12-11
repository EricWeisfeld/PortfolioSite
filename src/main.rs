//! A one-page portfolio. The words live in content.rs; this file is layout.

mod content;

use content::{GODOT_GAMES, Gallery, GodotGame, Link, PROFILE, PROJECTS, Project};
use dioxus::prelude::*;

const MAIN_CSS: Asset = asset!("/assets/main.css");
const FAVICON: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'%3E%3Crect width='32' height='32' rx='8' fill='%235eead4'/%3E%3Cpath d='M10 11l-4 5 4 5M22 11l4 5-4 5M18 9l-4 14' stroke='%230b0f14' stroke-width='2.5' fill='none' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E";

fn main() {
    dioxus::launch(App);
}

/// The enlarged screenshot, if one is open: (game, shot) in GODOT_GAMES.
type Zoom = Signal<Option<(usize, usize)>>;

/// Links that have been filled in.
fn links() -> impl Iterator<Item = &'static Link> {
    PROFILE.links.iter().filter(|l| !l.url.is_empty())
}

#[component]
fn App() -> Element {
    use_context_provider(|| -> Zoom { Signal::new(None) });
    rsx! {
        document::Title { "{PROFILE.name} · Portfolio" }
        document::Meta { name: "description", content: PROFILE.intro }
        document::Link { rel: "icon", href: FAVICON }
        document::Stylesheet { href: MAIN_CSS }
        Header {}
        main {
            Hero {}
            Projects {}
            GodotGames {}
            About {}
            Contact {}
        }
        footer { class: "footer",
            div { class: "wrap",
                span { "© 2026 {PROFILE.name}" }
                span { "Built with Rust & Dioxus, compiled to WebAssembly." }
            }
        }
        Lightbox {}
    }
}

#[component]
fn Header() -> Element {
    rsx! {
        header { class: "header",
            div { class: "wrap header-inner",
                a { class: "brand", href: "#top", "{PROFILE.name}" }
                nav { class: "nav",
                    a { href: "#projects", "Web games" }
                    a { href: "#godot", "Godot games" }
                    a { href: "#about", "About" }
                    a { href: "#contact", "Contact" }
                }
            }
        }
    }
}

#[component]
fn Hero() -> Element {
    rsx! {
        section { id: "top", class: "hero wrap",
            p { class: "eyebrow", "{PROFILE.role}" }
            h1 { "Hi, I'm " span { class: "accent", "{PROFILE.name}" } "." }
            p { class: "lede", "{PROFILE.intro}" }
            div { class: "actions",
                a { class: "btn primary", href: "#projects", "See my projects" }
                for link in links() {
                    a { class: "btn", href: link.url, target: "_blank", rel: "noopener", "{link.label}" }
                }
            }
        }
    }
}

#[component]
fn Projects() -> Element {
    rsx! {
        section { id: "projects", class: "section wrap",
            div { class: "section-head",
                h2 { "Web games" }
                p { "Rust and Dioxus, live and playable in your browser." }
            }
            div { class: "projects",
                for project in PROJECTS.iter() {
                    {project_card(project)}
                }
            }
        }
    }
}

fn project_card(p: &Project) -> Element {
    rsx! {
        article { class: "project", style: "--project: {p.accent}",
            a { class: "shot", href: p.url, target: "_blank", rel: "noopener",
                div { class: "shot-bar",
                    span { class: "dots", i {} i {} i {} }
                    span { class: "url", "{p.domain}" }
                }
                img { src: p.image, alt: p.image_alt, loading: "lazy" }
            }
            div { class: "project-body",
                p { class: "project-meta", "{p.kind} · {p.period}" }
                h3 { "{p.name}" }
                p { class: "tagline", "{p.tagline}" }
                p { "{p.description}" }
                ul { class: "highlights",
                    for h in p.highlights.iter() {
                        li { "{h}" }
                    }
                }
                ul { class: "tags",
                    for t in p.tech.iter() {
                        li { "{t}" }
                    }
                }
                div { class: "actions",
                    a { class: "btn primary", href: p.url, target: "_blank", rel: "noopener", "Play it ↗" }
                    if !p.source.is_empty() {
                        a { class: "btn", href: p.source, target: "_blank", rel: "noopener", "Source" }
                    }
                }
            }
        }
    }
}

#[component]
fn About() -> Element {
    rsx! {
        section { id: "about", class: "section wrap",
            div { class: "section-head",
                h2 { "About" }
            }
            div { class: "about",
                div { class: "about-text",
                    for para in PROFILE.about.iter() {
                        p { "{para}" }
                    }
                }
                div { class: "skills",
                    for group in PROFILE.skills.iter() {
                        h3 { "{group.title}" }
                        ul { class: "tags",
                            for s in group.items.iter() {
                                li { "{s}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn Contact() -> Element {
    rsx! {
        section { id: "contact", class: "section wrap contact",
            h2 { "Get in touch" }
            p { "Interested in my work, or want to talk about a role? I'd love to hear from you." }
            div { class: "actions center",
                if !PROFILE.email.is_empty() {
                    a { class: "btn primary", href: "mailto:{PROFILE.email}", "{PROFILE.email}" }
                }
                for link in links() {
                    a { class: "btn", href: link.url, target: "_blank", rel: "noopener", "{link.label}" }
                }
            }
        }
    }
}

#[component]
fn GodotGames() -> Element {
    let zoom = use_context::<Zoom>();
    rsx! {
        section { id: "godot", class: "section wrap",
            div { class: "section-head",
                h2 { "Godot games" }
                p { "Built in Godot 4 with C#. Click a screenshot to enlarge it." }
            }
            div { class: "projects",
                for (i, game) in GODOT_GAMES.iter().enumerate() {
                    {godot_card(i, game, zoom)}
                }
            }
        }
    }
}

fn godot_card(i: usize, g: &GodotGame, zoom: Zoom) -> Element {
    let (class, cols) = match g.gallery {
        Gallery::Wide => ("gallery wide", g.shots.len().saturating_sub(1).max(1)),
        Gallery::Phone => ("gallery phone", g.shots.len()),
    };
    rsx! {
        article { class: "project", style: "--project: {g.accent}",
            div { class, style: "--cols: {cols}",
                for (k, shot) in g.shots.iter().enumerate() {
                    button {
                        class: "thumb",
                        r#type: "button",
                        title: "View larger",
                        onclick: move |_| {
                            let mut zoom = zoom;
                            zoom.set(Some((i, k)));
                        },
                        img { src: shot.image, alt: shot.alt, loading: "lazy" }
                    }
                }
            }
            div { class: "project-body",
                p { class: "project-meta", "{g.kind} · {g.period}" }
                h3 { "{g.name}" }
                p { "{g.summary}" }
                ul { class: "highlights",
                    for h in g.highlights.iter() {
                        li { "{h}" }
                    }
                }
                ul { class: "tags",
                    for t in g.tech.iter() {
                        li { "{t}" }
                    }
                }
                if !g.source.is_empty() {
                    div { class: "actions",
                        a { class: "btn", href: g.source, target: "_blank", rel: "noopener", "Source" }
                    }
                }
            }
        }
    }
}

/// Move the open screenshot by `by` within its game, wrapping round.
fn step(mut zoom: Zoom, by: isize) {
    if let Some((g, s)) = zoom() {
        let n = GODOT_GAMES[g].shots.len() as isize;
        zoom.set(Some((g, (s as isize + by).rem_euclid(n) as usize)));
    }
}

#[component]
fn Lightbox() -> Element {
    let mut zoom = use_context::<Zoom>();
    let Some((g, s)) = zoom() else {
        return rsx! {};
    };
    let game = &GODOT_GAMES[g];
    let shot = &game.shots[s];
    let n = game.shots.len();
    rsx! {
        div {
            class: "lightbox",
            role: "dialog",
            aria_label: "{game.name} screenshot",
            tabindex: "-1",
            onmounted: move |e| async move {
                let _ = e.set_focus(true).await;
            },
            onclick: move |_| zoom.set(None),
            onkeydown: move |e| match e.key() {
                Key::Escape => zoom.set(None),
                Key::ArrowLeft => step(zoom, -1),
                Key::ArrowRight => step(zoom, 1),
                _ => {}
            },
            figure { onclick: move |e| e.stop_propagation(),
                img { src: shot.image, alt: shot.alt }
                figcaption {
                    span { "{shot.alt}" }
                    span { class: "count", "{s + 1} / {n}" }
                }
            }
            if n > 1 {
                button {
                    class: "lb-nav prev",
                    r#type: "button",
                    aria_label: "Previous screenshot",
                    onclick: move |e| {
                        e.stop_propagation();
                        step(zoom, -1);
                    },
                    "‹"
                }
                button {
                    class: "lb-nav next",
                    r#type: "button",
                    aria_label: "Next screenshot",
                    onclick: move |e| {
                        e.stop_propagation();
                        step(zoom, 1);
                    },
                    "›"
                }
            }
            button { class: "lb-close", r#type: "button", aria_label: "Close", "×" }
        }
    }
}
