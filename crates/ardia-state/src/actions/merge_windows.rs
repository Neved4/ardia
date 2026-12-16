use super::*;

fn regular(w: &BrowserWindow) -> bool {
    w.kind == WindowKind::Main && !w.profile_id.is_incognito()
}

fn priority(tab: &Tab) -> (bool, bool, bool) {
    (
        tab.page.has_page(),
        tab.live.discarded || tab.page.wake.is_some(),
        tab.page.is_asleep(),
    )
}

impl Tx<'_> {
    pub(super) fn merge_windows(&mut self, window: &WindowId) -> Result<(), ActionError> {
        let target = self.require_window(window)?;
        if !regular(&target) {
            return Err(ActionError::Invalid("only regular windows can merge"));
        }
        let sources: Vec<_> = self
            .s
            .window_order
            .iter()
            .filter(|id| *id != window)
            .filter_map(|id| self.s.windows.get(id))
            .filter(|w| regular(w))
            .cloned()
            .collect();
        if sources.is_empty() {
            return Ok(());
        }
        let moving: HashSet<_> = sources.iter().map(|w| w.id.clone()).collect();
        let mut slots = Vec::new();
        let mut owners: HashMap<String, TabId> = HashMap::new();
        let mut shared = Vec::new();
        let mut extra = HashSet::new();
        for w in std::iter::once(&target).chain(&sources) {
            for id in &w.tab_ids {
                let t = self.require_listed_tab(id)?;
                if crate::pin_share::shares(self.s, Some(&t)) {
                    let key = crate::tab_share::family_key(&t);
                    shared.push((id.clone(), key.clone()));
                    if let Some(owner) = owners.get_mut(&key) {
                        if priority(&t) > priority(&self.s.tabs[&*owner]) {
                            *owner = id.clone();
                        }
                        extra.insert(id.clone());
                        continue;
                    }
                    owners.insert(key, id.clone());
                }
                slots.push(id.clone());
            }
        }
        let mut replace = HashMap::new();
        for (id, key) in &shared {
            let owner = &owners[key];
            if owner != id {
                replace.insert(id.clone(), owner.clone());
            }
        }
        let remap = |id: &mut TabId| {
            if let Some(owner) = replace.get(id) {
                *id = owner.clone();
            }
        };
        for id in &mut slots {
            remap(id);
            if replace.is_empty() && self.s.tabs[&*id].window_id == *window {
                continue;
            }
            let tab = self
                .tab_mut(id)
                .ok_or(ActionError::Invalid("missing merged tab"))?;
            tab.window_id = window.clone();
            if let Some(opener) = &mut tab.opener_id {
                remap(opener);
            }
            if let Some(previous) = &mut tab.close_return_to {
                remap(previous);
            }
        }
        if let Some(w) = self.window_mut(window) {
            w.tab_ids = slots;
            for id in w
                .active_tab_ids
                .values_mut()
                .chain(w.chrome.selection.iter_mut())
                .chain(w.chrome.selection_anchor.iter_mut())
            {
                remap(id);
            }
        }
        if !self.s.groups.is_empty() {
            let mut groups = groups::leave_groups(&self.s.groups, &extra);
            for g in groups.values_mut() {
                if moving.contains(&g.window_id) || g.window_id == *window {
                    let g = Arc::make_mut(g);
                    g.window_id = window.clone();
                    g.tab_ids.iter_mut().for_each(remap);
                    if let Some(id) = &mut g.pinned_opener_id {
                        remap(id);
                    }
                }
            }
            self.set_groups(groups);
        }
        if self
            .s
            .splits
            .values()
            .any(|s| moving.contains(&s.window_id))
        {
            for split in self.splits_mut().values_mut() {
                if moving.contains(&split.window_id) {
                    Arc::make_mut(split).window_id = window.clone();
                }
            }
        }
        if !replace.is_empty() {
            Arc::make_mut(&mut self.s.tabs).retain(|id, _| !replace.contains_key(id));
            for id in replace.keys() {
                self.note_tab(id, Topics::TABS, false);
            }
        }
        for source in sources {
            if let Some(w) = self.window_mut(&source.id) {
                w.tab_ids.clear();
                w.active_tab_ids.clear();
            }
            self.close_window(&source.id, false);
        }
        self.reorder_window(window);
        Ok(())
    }
}
