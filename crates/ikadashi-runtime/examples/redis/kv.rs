use ikadashi_runtime::{Application, Transition};
use std::{collections::BTreeMap, convert::Infallible};

#[derive(Default, Clone)]
pub(crate) struct Kv(BTreeMap<String, String>);

#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Set(pub(crate) String, pub(crate) String);

impl Application for Kv {
    type Command = Set;
    type Reply = ();
    type Query = String;
    type Value = Option<String>;
    type Event = Infallible;

    fn apply(&mut self, Set(key, value): &Set) -> Transition<(), Infallible> {
        self.0.insert(key.clone(), value.clone());
        Transition {
            reply: (),
            events: vec![],
        }
    }
    fn query(&self, key: String) -> Option<String> {
        self.0.get(&key).cloned()
    }
}
