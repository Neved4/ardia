use super::*;

pub(super) fn folder_tile(
    c: &Chrome,
    glass_group: u64,
    folder: &TileFolder,
    members: &folders::FolderMembers,
    width: f32,
) -> AnyElement {
    let drag_source = members.first().map(|lead| {
        (
            drag_payload(c, lead),
            c.drag_source(),
            Arc::clone(lead),
            folder.clone(),
            std::rc::Rc::clone(members),
            DropContext::new(c),
        )
    });
    let key = c.window.id.as_str().to_owned();
    let open = folders::folder_open(&c.window.id, &folder.id);
    let lit = open
        || members
            .iter()
            .any(|t| pinned_split::partners_active(c, &t.id));
    let hover_key = folders::folder_hover_key(&folder.id);
    let hovered = row_look::is_hovered(&key, &hover_key);
    let hover_redraw = crate::window::panes::redraw_part();
    let hover_window = key.clone();
    TileStyle::of(c)
        .control(c.look, glass_group)
        .folder(row_id("folder-tile", &folder.id), width, lit, Some(hovered))
        .a11y_button(folders::folder_label(folder))
        .aria_expanded(open)
        .debug_selector(|| "folder-tile".into())
        .on_hover(crate::sidebar::scroll_hold::held_hover(
            hover_window.clone(),
            format!("folder-tile:{hover_key}"),
            move |hovered, window, cx| {
                row_look::set_hovered(
                    &hover_window,
                    &hover_key,
                    *hovered,
                    hover_redraw,
                    window,
                    cx,
                )
            },
        ))
        .on_mouse_down(MouseButton::Left, folders::folder_press(c, folder))
        .on_mouse_down(MouseButton::Right, {
            let emit = c.emit.clone();
            let folder = folder.id.clone();
            move |event, window, cx| {
                cx.stop_propagation();
                emit.send(
                    Msg::Menu(Some((
                        MenuTarget::TileFolderActions(folder.clone()),
                        event.position,
                    ))),
                    window,
                    cx,
                );
            }
        })
        .when_some(
            drag_source,
            move |this, (payload, source, tab, folder, members, drops)| {
                let press_key = key.clone();
                let lead = payload.tab.clone();
                this.on_mouse_down(MouseButton::Left, move |event, _, _| {
                    drag::note_press(&press_key, event.position)
                })
                .on_drag(payload, move |_, grab, window, cx| {
                    let props = source.snapshot();
                    let c = props.chrome().ink();
                    let mut ghost =
                        Ghost::new(&c, &tab, DragKind::Tile, drag::row_ghost_width(&c), width);
                    ghost.favicon = Favicon::Glyph(Icon::Folder);
                    let members = folders::folder_ghost(&c, &mut ghost, &folder, &members);
                    drag::begin(&key, &lead, DragKind::Tile, &drops, grab, &ghost);
                    drag::begin_folder(&key, &folder.id, members);
                    hover_card::dismiss(&key, window, cx);
                    window.refresh();
                    ghost.card = ghost.card.snapped(window);
                    cx.new(|_| ghost.view())
                })
            },
        )
        .child(folders::folder_mosaic(c, members))
        .into_any_element()
}
