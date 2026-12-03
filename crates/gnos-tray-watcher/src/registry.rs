//! The watcher's state, free of any bus: which items and hosts are
//! registered, and who owns each, so a client that leaves takes its
//! registrations with it.

/// The object path an item uses when it registers by bus name alone.
pub const DEFAULT_ITEM_PATH: &str = "/StatusNotifierItem";

#[derive(Clone, Debug, PartialEq, Eq)]
struct Registration {
    /// What hosts read: `service/path`.
    id: String,
    /// The unique bus name of the client that registered it.
    owner: String,
}

/// Registered items and hosts, in registration order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Registry {
    items: Vec<Registration>,
    hosts: Vec<Registration>,
}

/// The id hosts read for an item registered by `sender` with `argument`.
///
/// The specification lets an item pass its bus name (well-known or unique),
/// and libappindicator passes its object path instead; both name one
/// object, written `service/path`.
pub fn item_id(sender: &str, argument: &str) -> Option<String> {
    if argument.is_empty() {
        return None;
    }
    if argument.starts_with('/') {
        return Some(format!("{sender}{argument}"));
    }
    match argument.find('/') {
        Some(_) => Some(argument.to_owned()),
        None => Some(format!("{argument}{DEFAULT_ITEM_PATH}")),
    }
}

impl Registry {
    /// Register an item. Returns its id when it is new.
    pub fn register_item(&mut self, sender: &str, argument: &str) -> Option<String> {
        let id = item_id(sender, argument)?;
        if self.items.iter().any(|r| r.id == id) {
            return None;
        }
        self.items.push(Registration {
            id: id.clone(),
            owner: sender.to_owned(),
        });
        Some(id)
    }

    /// Register a host. Returns true when it is new.
    pub fn register_host(&mut self, sender: &str, argument: &str) -> bool {
        let id = if argument.is_empty() {
            sender
        } else {
            argument
        };
        if self.hosts.iter().any(|r| r.id == id) {
            return false;
        }
        self.hosts.push(Registration {
            id: id.to_owned(),
            owner: sender.to_owned(),
        });
        true
    }

    /// A bus name lost its owner: drop what it registered, or what it
    /// names. Returns the items and the number of hosts removed.
    pub fn name_vanished(&mut self, name: &str) -> (Vec<String>, usize) {
        let gone = |r: &Registration| {
            r.owner == name || r.id == name || r.id.split('/').next() == Some(name)
        };
        let items = self
            .items
            .iter()
            .filter(|r| gone(r))
            .map(|r| r.id.clone())
            .collect();
        self.items.retain(|r| !gone(r));
        let before = self.hosts.len();
        self.hosts.retain(|r| !gone(r));
        (items, before - self.hosts.len())
    }

    pub fn items(&self) -> Vec<String> {
        self.items.iter().map(|r| r.id.clone()).collect()
    }

    pub fn has_host(&self) -> bool {
        !self.hosts.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_item_is_named_service_then_path() {
        assert_eq!(
            item_id(":1.5", "org.kde.StatusNotifierItem-3566-1").as_deref(),
            Some("org.kde.StatusNotifierItem-3566-1/StatusNotifierItem")
        );
        assert_eq!(
            item_id(":1.5", "/org/ayatana/NotificationItem/tty7").as_deref(),
            Some(":1.5/org/ayatana/NotificationItem/tty7")
        );
        assert_eq!(
            item_id(":1.5", ":1.5").as_deref(),
            Some(":1.5/StatusNotifierItem")
        );
        assert_eq!(item_id(":1.5", ""), None);
    }

    #[test]
    fn an_item_registers_once() {
        let mut r = Registry::default();
        assert!(r.register_item(":1.5", "/a").is_some());
        assert!(r.register_item(":1.5", "/a").is_none());
        assert_eq!(r.items(), vec![":1.5/a".to_owned()]);
    }

    #[test]
    fn a_client_that_leaves_takes_its_items_and_hosts() {
        let mut r = Registry::default();
        r.register_item(":1.5", "/a");
        r.register_item(":1.5", "org.example.Item");
        r.register_item(":1.6", "/b");
        assert!(r.register_host(":1.9", "org.kde.StatusNotifierHost-1"));
        assert!(r.has_host());
        let (items, hosts) = r.name_vanished(":1.5");
        assert_eq!(items.len(), 2);
        assert_eq!(hosts, 0);
        assert_eq!(r.items(), vec![":1.6/b".to_owned()]);
        assert_eq!(r.name_vanished(":1.9"), (vec![], 1));
        assert!(!r.has_host());
    }

    #[test]
    fn a_well_known_name_that_vanishes_takes_its_item() {
        let mut r = Registry::default();
        r.register_item(":1.7", "org.example.Item");
        let (items, _) = r.name_vanished("org.example.Item");
        assert_eq!(
            items,
            vec!["org.example.Item/StatusNotifierItem".to_owned()]
        );
    }
}
