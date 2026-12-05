use ardia_state::groups::{Groups, TabGroup, ancestors, depth, descendants, root};
use ardia_state::ids::{GroupId, ProfileId, WindowId};
use std::sync::Arc;

const NAMES: [&str; 4] = ["g0", "g1", "g2", "g3"];

fn groups_from(parents: [usize; 4]) -> Groups {
    (0..NAMES.len())
        .map(|i| {
            let mut group = TabGroup::new(
                GroupId::new(NAMES[i]),
                WindowId::new("w"),
                ProfileId::new("p"),
                Vec::new(),
                0,
            );
            group.parent_id = match parents[i] {
                0 => None,
                k => Some(GroupId::new(NAMES[k - 1])),
            };
            (GroupId::new(NAMES[i]), Arc::new(group))
        })
        .collect()
}

#[test]
fn nesting_walks_terminate_and_stay_in_bounds_on_every_parent_map_of_four_groups() {
    let mut checked = 0;
    for code in 0..5usize.pow(NAMES.len() as u32) {
        let mut parents = [0usize; 4];
        let mut rest = code;
        for slot in parents.iter_mut() {
            *slot = rest % 5;
            rest /= 5;
        }
        let groups = groups_from(parents);
        for name in NAMES {
            let up = ancestors(&groups, name);
            assert!(up.len() <= NAMES.len() - 1, "{parents:?}: {name} has {up:?}");
            assert!(up.iter().all(|g| g.as_str() != name), "{parents:?}: {name} is its own ancestor");
            assert!(depth(&groups, name) == up.len());
            let top = root(&groups, name).expect("a group in the map has a root");
            assert!(groups.contains_key(top.as_str()), "{parents:?}: root {top:?} is not a group");
            let below = descendants(&groups, name);
            assert!(below.len() <= NAMES.len() - 1);
            assert!(below.iter().all(|g| g.as_str() != name));
            checked += 1;
        }
    }
    assert_eq!(checked, 5usize.pow(4) * NAMES.len());
}
