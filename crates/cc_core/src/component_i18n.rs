//! Translations of a component's parameters (issue #749). The file keeps
//! one canonical name per parameter; each interface language may give it a
//! translated name, a label and labels for its choices. The translated
//! names are aliases: they are accepted wherever a name is read and turned
//! into the canonical one before anything is stored.

use crate::component::{ComponentDef, ComponentParam};
use crate::expr;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

/// Most languages a component is translated to.
pub const MAX_LANGUAGES: usize = 64;

/// A parameter in one language.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ParamText {
    /// The translated name, a valid name as the canonical one is.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// The text shown, where it differs from the name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
}

/// A component's texts in one language, by canonical parameter name.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ComponentTexts {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, ParamText>,
    /// The labels of the choices of choice parameters, by choice key.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub choices: BTreeMap<String, BTreeMap<String, String>>,
}

impl ComponentTexts {
    pub fn is_empty(&self) -> bool {
        self.params.is_empty() && self.choices.is_empty()
    }
}

/// Translations by language code (`en`, `pt-BR`…).
pub type Translations = BTreeMap<String, ComponentTexts>;

impl ComponentDef {
    /// The translated names and what they stand for. One that means
    /// different parameters in different languages, or that is already a
    /// name of the component, stands for nothing.
    pub fn aliases(&self) -> BTreeMap<String, String> {
        let mut out: BTreeMap<String, String> = BTreeMap::new();
        let mut unclear: BTreeSet<&str> = BTreeSet::new();
        for (param, text) in self.i18n.values().flat_map(|t| &t.params) {
            let name = text.name.as_str();
            if name.is_empty() || self.named(name) || self.param(param).is_none() {
                continue;
            }
            match out.get(name) {
                Some(other) if other != param => {
                    unclear.insert(name);
                }
                _ => {
                    out.insert(name.to_string(), param.clone());
                }
            }
        }
        out.retain(|name, _| !unclear.contains(name.as_str()));
        out
    }

    /// The canonical name `name` stands for: itself, unless it is a translated one.
    pub fn canonical(&self, name: &str) -> String {
        match self.param(name) {
            Some(_) => name.to_string(),
            None => self.aliases().remove(name).unwrap_or_else(|| name.to_string()),
        }
    }

    /// Write the canonical names where expressions, dimensions and actions
    /// use translated ones.
    pub fn use_canonical_names(&mut self) {
        for (alias, name) in self.aliases() {
            self.rename(&alias, &name);
        }
    }

    /// `param` as language `lang` shows it: its label and those of its choices translated.
    pub fn localized<'a>(&self, param: &'a ComponentParam, lang: &str) -> Cow<'a, ComponentParam> {
        let Some(texts) = self.i18n.get(lang) else { return Cow::Borrowed(param) };
        let text = texts.params.get(&param.name);
        let choices = texts.choices.get(&param.name);
        if text.is_none() && choices.is_none() {
            return Cow::Borrowed(param);
        }
        let mut out = param.clone();
        if let Some(shown) = text.and_then(|t| [&t.label, &t.name].into_iter().find(|s| !s.is_empty())) {
            out.label.clone_from(shown);
        }
        for choice in &mut out.choices {
            if let Some(label) = choices.and_then(|c| c.get(&choice.key)).filter(|l| !l.is_empty()) {
                choice.label.clone_from(label);
            }
        }
        Cow::Owned(out)
    }

    /// Every parameter as language `lang` shows it.
    pub fn localized_params(&self, lang: &str) -> Vec<ComponentParam> {
        self.params.iter().map(|p| self.localized(p, lang).into_owned()).collect()
    }

    /// What is wrong with the translations, if anything.
    pub fn translation_problem(&self) -> Option<String> {
        if self.i18n.len() > MAX_LANGUAGES {
            return Some("too many languages".into());
        }
        for (lang, texts) in &self.i18n {
            let valid = |c: char| c.is_ascii_alphanumeric() || c == '-';
            if lang.is_empty() || lang.len() > 16 || !lang.chars().all(valid) {
                return Some(format!("'{lang}' is not a language code"));
            }
            let mut seen = BTreeSet::new();
            for (name, text) in &texts.params {
                if self.param(name).is_none() {
                    return Some(format!("{lang}: there is no parameter '{name}'"));
                }
                if too_long(&text.label) || too_long(&text.name) {
                    return Some(format!("{lang}: the texts of '{name}' are too long"));
                }
                let alias = text.name.as_str();
                if alias.is_empty() {
                    continue;
                }
                if !expr::is_valid_name(alias) {
                    return Some(format!("{lang}: '{alias}' is not a valid name (letters, digits and _)"));
                }
                if (alias != name && self.named(alias)) || !seen.insert(alias) {
                    return Some(format!("{lang}: the name '{alias}' is already used"));
                }
            }
            for (name, labels) in &texts.choices {
                let Some(param) = self.param(name) else {
                    return Some(format!("{lang}: there is no parameter '{name}'"));
                };
                for (key, label) in labels {
                    if !param.choices.iter().any(|c| c.key == *key) {
                        return Some(format!("{lang}: '{name}' has no choice '{key}'"));
                    }
                    if too_long(label) {
                        return Some(format!("{lang}: the label of '{key}' is too long"));
                    }
                }
            }
        }
        None
    }

    /// Drop the translations of parameters and choices that are gone. Returns how many.
    pub fn prune_translations(&mut self) -> usize {
        let choices: BTreeMap<&str, BTreeSet<&str>> =
            self.params.iter().map(|p| (p.name.as_str(), p.choices.iter().map(|c| c.key.as_str()).collect())).collect();
        let mut dropped = 0;
        for texts in self.i18n.values_mut() {
            let before = texts.params.len() + texts.choices.values().map(BTreeMap::len).sum::<usize>();
            texts.params.retain(|name, _| choices.contains_key(name.as_str()));
            for (name, labels) in &mut texts.choices {
                labels.retain(|key, _| choices.get(name.as_str()).is_some_and(|c| c.contains(key.as_str())));
            }
            texts.choices.retain(|_, labels| !labels.is_empty());
            dropped += before - texts.params.len() - texts.choices.values().map(BTreeMap::len).sum::<usize>();
        }
        self.i18n.retain(|_, texts| !texts.is_empty());
        dropped
    }

    /// Carry the translations of a renamed parameter along.
    pub(crate) fn rename_translations(&mut self, old: &str, new: &str) {
        for texts in self.i18n.values_mut() {
            if let Some(t) = texts.params.remove(old) {
                texts.params.insert(new.to_string(), t);
            }
            if let Some(c) = texts.choices.remove(old) {
                texts.choices.insert(new.to_string(), c);
            }
        }
    }
}

fn too_long(text: &str) -> bool {
    text.len() > crate::component_script::MAX_TEXT_LEN
}
