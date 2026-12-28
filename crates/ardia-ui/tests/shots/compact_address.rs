use super::*;

const PAGE: &str = "https://www.example.com/docs/guides/getting-started?tab=mac";

#[derive(Clone, Copy)]
struct Stage {
    name: &'static str,
    layout: TabLayout,
    side: &'static str,
    style: &'static str,
    appearance: &'static str,
    tabs: usize,
}

fn opened(host: &MockUiHost, window: &WindowId, url: &str, title: &str) -> TabId {
    let tab = host
        .store()
        .dispatch(Action::NewTab {
            window: window.clone(),
            tab: NewTab {
                url: Some(url.into()),
                ..NewTab::default()
            },
        })
        .expect("a new tab")
        .tab
        .expect("a tab id");
    host.dispatch(Action::UpdatePage {
        tab: tab.clone(),
        update: ardia_state::actions::PageUpdate {
            title: Some(title.into()),
            ..Default::default()
        },
    });
    tab
}

fn staged(stage: Stage, address: &str) -> (Shot, Vec<TabId>) {
    let mut tabs = Vec::new();
    let shot = Shot::open(|host, window| {
        host.dispatch(Action::SetTabLayout {
            window: Some(window.clone()),
            layout: stage.layout,
        });
        host.dispatch(Action::UpdateSettings {
            patch: SettingsPatch::new()
                .set("appearance", stage.appearance)
                .set("interfaceStyle", stage.style)
                .set("sidebarSide", stage.side)
                .set("tabAddressStyle", address),
            from_sync: false,
        });
        for n in 0..stage.tabs {
            let url = format!("https://site{n}.example/");
            tabs.push(opened(host, window, &url, &format!("Site {n}")));
        }
        tabs.push(opened(host, window, PAGE, "Getting started"));
    });
    (shot, tabs)
}

fn press_on(shot: &mut Shot, selector: &str) {
    let at = bounds_of(shot, selector).center();
    press(shot, at);
    shot.settle();
}

fn row(stage: Stage, tab: &TabId) -> String {
    match stage.layout {
        TabLayout::Top => format!("strip-title:{tab}"),
        TabLayout::Sidebar => format!("tab-row:{tab}"),
    }
}

fn shoot_each_press(stage: Stage) {
    let save = |shot: &mut Shot, step: &str| {
        shot.save(&format!("compact-address-{}-{step}", stage.name), 0, 420);
    };
    let (mut before, _) = staged(stage, "separate");
    save(&mut before, "0-separate");
    let (mut shot, tabs) = staged(stage, "compact");
    let tab = tabs.last().expect("the page's tab").clone();
    save(&mut shot, "1-host");
    let at = bounds_of(&mut shot, &row(stage, &tab)).center();
    press(&mut shot, at);
    save(&mut shot, "2-address");
    press(&mut shot, at);
    save(&mut shot, "3-editing");
    key(&mut shot, "escape");
    key(&mut shot, "cmd-l");
    save(&mut shot, "4-command-bar");
}

pub(super) fn shoot_the_address_in_the_tab() {
    let sidebar = Stage {
        name: "sidebar-light",
        layout: TabLayout::Sidebar,
        side: "left",
        style: "glass",
        appearance: "light",
        tabs: 3,
    };
    for stage in [
        sidebar,
        Stage {
            name: "sidebar-right-dark",
            side: "right",
            appearance: "dark",
            ..sidebar
        },
        Stage {
            name: "sidebar-classic",
            style: "classic",
            ..sidebar
        },
        Stage {
            name: "strip-light",
            layout: TabLayout::Top,
            ..sidebar
        },
        Stage {
            name: "strip-classic-dark",
            layout: TabLayout::Top,
            style: "classic",
            appearance: "dark",
            ..sidebar
        },
        Stage {
            name: "strip-crowded",
            layout: TabLayout::Top,
            tabs: 24,
            ..sidebar
        },
    ] {
        shoot_each_press(stage);
    }
}

pub(super) fn shoot_a_top_app_showing_its_address() {
    let stage = Stage {
        name: "top-app",
        layout: TabLayout::Sidebar,
        side: "left",
        style: "glass",
        appearance: "light",
        tabs: 5,
    };
    let (mut shot, tabs) = staged(stage, "compact");
    for tab in &tabs {
        shot.act(Action::SetPin {
            tab: tab.clone(),
            pin: Some(ardia_state::model::TabPin::TILE),
        });
    }
    let tile = format!("tile:{}", tabs[1]);
    for (n, step) in ["selected", "address", "editing"].into_iter().enumerate() {
        press_on(&mut shot, &tile);
        shot.save(&format!("compact-address-top-app-{n}-{step}"), 0, 420);
    }
}

pub(super) fn shoot_a_split_showing_its_address() {
    for (name, layout, half) in [
        ("split-strip", TabLayout::Top, "strip-split-title"),
        ("split-sidebar", TabLayout::Sidebar, "split-pane"),
    ] {
        let stage = Stage {
            name,
            layout,
            side: "left",
            style: "glass",
            appearance: "light",
            tabs: 3,
        };
        let (mut shot, tabs) = staged(stage, "compact");
        shot.act(Action::SplitTabs {
            tabs: vec![tabs[2].clone(), tabs[3].clone()],
            orientation: ardia_state::model::Orientation::Horizontal,
        });
        shot.act(Action::ActivateTab {
            tab: tabs[3].clone(),
        });
        shot.save(&format!("compact-address-{name}-0-host"), 0, 420);
        for step in ["1-address", "2-editing"] {
            press_on(&mut shot, &format!("{half}:{}", tabs[3]));
            shot.save(&format!("compact-address-{name}-{step}"), 0, 420);
        }
        key(&mut shot, "cmd-l");
        shot.save(&format!("compact-address-{name}-3-command-bar"), 0, 420);
    }
}
