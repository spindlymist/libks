use std::collections::HashSet;
use std::fmt;

use crate::{
    item::{Item, PropertyItem, SectionItem},
    span::Span,
    whitespace::{LineEnding, Padding2, Padding4},
};

#[derive(Debug, Clone)]
pub struct Section {
    pub header: SectionItem,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, Copy)]
pub struct SectionReader<'a> {
    pub(crate) section: &'a Section,
    pub(crate) source: &'a str,
}

#[derive(Debug)]
pub struct SectionWriter<'a> {
    pub(crate) section: &'a mut Section,
    pub(crate) source: &'a str,
}

impl Section {
    pub fn new<S: Into<String>>(name: S, line_ending: LineEnding) -> Self {
        Self {
            header: SectionItem {
                key: Span::String(name.into()),
                padding: Padding2::default(),
                line_ending,
            },
            items: Vec::new(),
        }
    }
    
    pub fn set_key<K: Into<String>>(&mut self, key: K) {
        self.header.key = Span::String(key.into());
    }
    
    pub fn set_header_padding<S1, S2>(&mut self, before: S1, after: S2)
    where
        S1: Into<String>,
        S2: Into<String>,
    {
        self.header.padding.0 = Span::String(before.into());
        self.header.padding.1 = Span::String(after.into());
    }
}

impl From<SectionItem> for Section {
    fn from(header: SectionItem) -> Self {
        Self {
            header,
            items: Vec::new(),
        }
    }
}

impl<'a> IntoIterator for Section {
    type Item = Item;
    type IntoIter = <Vec<Item> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

impl<'a> IntoIterator for &'a Section {
    type Item = &'a Item;
    type IntoIter = std::slice::Iter<'a, Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

impl<'a> IntoIterator for &'a mut Section {
    type Item = &'a mut Item;
    type IntoIter = std::slice::IterMut<'a, Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter_mut()
    }
}

impl<'a> SectionReader<'a> {
    pub fn new<S: AsRef<str> + ?Sized>(section: &'a Section, source: &'a S) -> Self {
        Self {
            section,
            source: source.as_ref(),
        }
    }
    
    pub fn inner(&self) -> &Section {
        &self.section
    }
    
    pub fn header(&self) -> &SectionItem {
        &self.section.header
    }
    
    pub fn key(&self) -> &'a str {
        self.section.header.key.to_str(self.source)
    }
    
    pub fn header_padding(&self) -> (&'a str, &'a str) {
        let before = self.section.header.padding.0.to_str(self.source);
        let after = self.section.header.padding.1.to_str(self.source);
        (before, after)
    }
    
    pub fn items(&self) -> &[Item] {
        &self.section.items
    }
    
    fn find_prop<K: AsRef<str>>(&self, key: K) -> Option<&'a PropertyItem> {
        for item in self.section.items.iter().rev() {
            let Item::Property(prop) = item else { continue };
            if prop.key.to_str(self.source)
                .eq_ignore_ascii_case(key.as_ref())
            {
                return Some(&prop);
            }
        }
        None
    }
    
    pub fn has<K: AsRef<str>>(&self, key: K) -> bool {
        self.find_prop(key).is_some()
    }
    
    pub fn get<K: AsRef<str>>(&self, key: K) -> Option<&'a str> {
        self.find_prop(key)
            .map(|prop| prop.value.to_str(self.source))
    }
    
    pub fn iter_props(&self) -> SectionPropsIter<'a> {
        SectionPropsIter::from(self)
    }
    
    pub fn iter_items(&'a self) -> std::slice::Iter<'a, Item> {
        self.section.items.iter()
    }
}

impl<'a> IntoIterator for &'a SectionReader<'a> {
    type Item = (&'a str, &'a str);
    type IntoIter = SectionPropsIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_props()
    }
}

impl<'a> fmt::Display for SectionReader<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.section.header.with_source(self.source).fmt(f)?;
        for item in &self.section.items {
            item.with_source(self.source).fmt(f)?;
        }
        Ok(())
    }
}

impl<'a> SectionWriter<'a> {
    pub fn new<S: AsRef<str> + ?Sized>(section: &'a mut Section, source: &'a S) -> Self {
        Self {
            section,
            source: source.as_ref(),
        }
    }
    
    pub fn inner(&self) -> &Section {
        &self.section
    }
    
    pub fn header(&self) -> &SectionItem {
        &self.section.header
    }
    
    pub fn key(&'a self) -> &'a str {
        self.section.header.key.to_str(self.source)
    }
    
    pub fn header_padding(&'a self) -> (&'a str, &'a str) {
        let before = self.section.header.padding.0.to_str(self.source);
        let after = self.section.header.padding.1.to_str(self.source);
        (before, after)
    }
    
    pub fn set_header_padding<S1, S2>(&mut self, before: S1, after: S2)
    where
        S1: Into<String>,
        S2: Into<String>,
    {
        self.section.set_header_padding(before, after);
    }

    pub fn set_header_line_ending(&mut self, line_ending: LineEnding) {
        self.section.header.line_ending = line_ending;
    }
    
    pub fn items(&self) -> &[Item] {
        &self.section.items
    }
    
    pub fn items_mut(&mut self) -> &mut Vec<Item> {
        &mut self.section.items
    }
    
    fn find_prop<K: AsRef<str>>(&self, key: K) -> Option<&PropertyItem> {
        for item in self.section.items.iter().rev() {
            let Item::Property(prop) = item else { continue };
            if prop.key.to_str(self.source)
                .eq_ignore_ascii_case(key.as_ref())
            {
                return Some(&prop);
            }
        }
        None
    }
    
    fn find_prop_mut<K: AsRef<str>>(&mut self, key: K) -> Option<&mut PropertyItem> {
        for item in self.section.items.iter_mut().rev() {
            let Item::Property(prop) = item else { continue };
            if prop.key.to_str(self.source)
                .eq_ignore_ascii_case(key.as_ref())
            {
                return Some(prop);
            }
        }
        None
    }
    
    fn find_index_for_append(&self) -> usize {
        for i in (0..self.section.items.len()).rev() {
            match self.section.items[i] {
                Item::Blank(_) => continue,
                _ => return i + 1,
            }
        }
        0
    }
    
    pub fn has<K: AsRef<str>>(&self, key: K) -> bool {
        self.find_prop(key).is_some()
    }
    
    pub fn get<K: AsRef<str>>(&self, key: K) -> Option<&str> {
        self.find_prop(key)
            .map(|prop| prop.value.to_str(self.source))
    }
    
    pub fn append<K, V>(&mut self, key: K, value: V)
    where
        K: AsRef<str> + Into<String>,
        V: Into<String>
    {
        let index = self.find_index_for_append();
        let item = PropertyItem {
            key: Span::String(key.into()),
            value: Span::String(value.into()),
            value_is_quoted: false,
            padding: Padding4::default(),
            line_ending: self.section.header.line_ending,
        };
        self.section.items.insert(index, item.into());
    }
    
    pub fn set<K, V>(&mut self, key: K, value: V)
    where
        K: AsRef<str> + Into<String>,
        V: Into<String>
    {
        match self.find_prop_mut(key.as_ref()) {
            Some(prop) => prop.value = Span::String(value.into()),
            None => self.append(key, value),
        }
    }
    
    pub fn set_all<K, V>(&mut self, key: K, value: V)
    where
        K: AsRef<str> + Into<String>,
        V: Into<String>
    {
        let mut found = false;
        let value = value.into();
        
        for item in self.section.items.iter_mut() {
            let Item::Property(prop) = item else { continue };
            if prop.key.to_str(self.source)
                .eq_ignore_ascii_case(key.as_ref())
            {
                found = true;
                prop.value = Span::String(value.clone());
            }
        }
        
        if !found {
            self.append(key, value);
        }
    }
    
    pub fn replace<K, V>(&mut self, key: K, value: V) -> bool
    where
        K: AsRef<str>,
        V: Into<String>
    {
        match self.find_prop_mut(key.as_ref()) {
            Some(prop) => {
                prop.value = Span::String(value.into());
                true
            }
            None => false
        }
    }
    
    pub fn replace_all<K, V>(&mut self, key: K, value: V) -> bool
    where
        K: AsRef<str>,
        V: Into<String>
    {
        let mut found = false;
        let value = value.into();
        
        for item in self.section.items.iter_mut() {
            let Item::Property(prop) = item else { continue };
            if prop.key.to_str(self.source)
                .eq_ignore_ascii_case(key.as_ref())
            {
                found = true;
                prop.value = Span::String(value.clone());
            }
        }
        
        found
    }
    
    pub fn unset<K: AsRef<str>>(&mut self, key: K) {
        for i in (0..self.section.items.len()).rev() {
            let Item::Property(prop) = &self.section.items[i] else { continue };
            if prop.key.to_str(self.source)
                .eq_ignore_ascii_case(key.as_ref())
            {
                self.section.items.remove(i);
            }
        }
    }
    
    pub fn iter_props(&'a self) -> SectionPropsIter<'a> {
        SectionPropsIter::from(self)
    }
    
    pub fn iter_items(&'a self) -> std::slice::Iter<'a, Item> {
        self.section.items.iter()
    }
}

impl<'a> IntoIterator for &'a SectionWriter<'a> {
    type Item = (&'a str, &'a str);
    type IntoIter = SectionPropsIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_props()
    }
}

impl<'a> fmt::Display for SectionWriter<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.section.header.with_source(self.source).fmt(f)?;
        for item in &self.section.items {
            item.with_source(self.source).fmt(f)?;
        }
        Ok(())
    }
}

pub struct SectionPropsIter<'a> {
    items: std::iter::Rev<std::slice::Iter<'a, Item>>,
    source: &'a str,
    keys_seen: HashSet<String>,
}

impl<'a> From<&SectionReader<'a>> for SectionPropsIter<'a> {
    fn from(reader: &SectionReader<'a>) -> Self {
        Self {
            items: reader.section.items.iter().rev(),
            source: reader.source,
            keys_seen: HashSet::new(),
        }
    }
}

impl<'a> From<&'a SectionWriter<'a>> for SectionPropsIter<'a> {
    fn from(writer: &'a SectionWriter<'a>) -> Self {
        Self {
            items: writer.section.items.iter().rev(),
            source: writer.source,
            keys_seen: HashSet::new(),
        }
    }
}

impl<'a> Iterator for SectionPropsIter<'a> {
    type Item = (&'a str, &'a str);

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(item) = self.items.next() {
            let Item::Property(prop) = item else { continue };
            let key = prop.key.to_str(self.source);
            let value = prop.value.to_str(self.source);
            let key_lower = key.to_ascii_lowercase();
            if !self.keys_seen.insert(key_lower) {
                continue;
            }
            return Some((key, value));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

use super::*;
    use crate::test_macros::*;
    use crate::item::Item;
    use crate::whitespace::LineEnding;
    use crate::parse::Parser;
    
    const SOURCE: &'static str = "\
[Section]
; First set
Prop 0=Prop 0/Value 0
Prop 1=Prop 1/Value 0
Prop 2=Prop 2/Value 0

; Second set
PROP 0=Prop 0/Value 1
PROP 1=Prop 1/Value 1
PROP 2=Prop 2/Value 1

; Third set
prop 0=Prop 0/Value 2
prop 1=Prop 1/Value 2
prop 2=Prop 2/Value 2

error'd
";
    
    fn parse_section(source: &str) -> Section {
        let mut parser = Parser::new(source);
        let mut section = match parser.next() {
            Some(Item::Section(header)) => Section::from(header),
            _ => panic!("Source must start with section"),
        };
        for item in parser {
            match item {
                Item::Section(_) => panic!("Source must contain only one section"),
                _ => section.items.push(item),
            }
        }
        section
    }
    
    #[test]
    fn section_reader_display_works() {
        let section = parse_section(SOURCE);
        let reader = SectionReader::new(&section, SOURCE);
        
        assert_eq!(reader.to_string(), SOURCE);
    }
    
    #[test]
    fn section_reader_has_works() {
        let section = parse_section(SOURCE);
        let reader = SectionReader::new(&section, SOURCE);
        
        assert!(reader.has("Prop 0"));
        assert!(reader.has("Prop 1"));
        assert!(reader.has("Prop 2"));
        assert!(!reader.has("Prop 3"));
    }
    
    #[test]
    fn section_reader_get_works() {
        let section = parse_section(SOURCE);
        let reader = SectionReader::new(&section, SOURCE);
        
        assert_eq!(reader.get("Prop 0"), Some("Prop 0/Value 2"));
        assert_eq!(reader.get("Prop 1"), Some("Prop 1/Value 2"));
        assert_eq!(reader.get("Prop 2"), Some("Prop 2/Value 2"));
        assert_eq!(reader.get("Prop 3"), None);
    }
    
    #[test]
    fn section_reader_iter_props_works() {
        let section = parse_section(SOURCE);
        let reader = SectionReader::new(&section, SOURCE);

        let actual = HashMap::from_iter(reader.iter_props());
        let expected = HashMap::from([
            ("prop 0", "Prop 0/Value 2"),
            ("prop 1", "Prop 1/Value 2"),
            ("prop 2", "Prop 2/Value 2"),
        ]);
        assert_eq!(actual, expected);
    }
    
    #[test]
    fn section_writer_display_works() {
        let mut section = parse_section(SOURCE);
        let writer = SectionWriter::new(&mut section, SOURCE);
        
        assert_eq!(writer.to_string(), SOURCE);
    }
    
    #[test]
    fn section_writer_has_works() {
        let mut section = parse_section(SOURCE);
        let writer = SectionWriter::new(&mut section, SOURCE);
        
        assert!(writer.has("Prop 0"));
        assert!(writer.has("Prop 1"));
        assert!(writer.has("Prop 2"));
        assert!(!writer.has("Prop 3"));
    }
    
    #[test]
    fn section_writer_get_works() {
        let mut section = parse_section(SOURCE);
        let writer = SectionWriter::new(&mut section, SOURCE);
        
        assert_eq!(writer.get("Prop 0"), Some("Prop 0/Value 2"));
        assert_eq!(writer.get("Prop 1"), Some("Prop 1/Value 2"));
        assert_eq!(writer.get("Prop 2"), Some("Prop 2/Value 2"));
        assert_eq!(writer.get("Prop 3"), None);
    }
    
    #[test]
    fn section_writer_set_works() {
        let section = parse_section(SOURCE);
        // Update an existing prop
        {
            let mut section = section.clone();
            let mut writer = SectionWriter::new(&mut section, SOURCE);
            writer.set("Prop 0", "Prop 0/Value X");
            let expected = [
                comment!(" First set"),
                prop!("Prop 0" => "Prop 0/Value 0"),
                prop!("Prop 1" => "Prop 1/Value 0"),
                prop!("Prop 2" => "Prop 2/Value 0"),
                blank!(),
                comment!(" Second set"),
                prop!("PROP 0" => "Prop 0/Value 1"),
                prop!("PROP 1" => "Prop 1/Value 1"),
                prop!("PROP 2" => "Prop 2/Value 1"),
                blank!(),
                comment!(" Third set"),
                prop!("prop 0" => "Prop 0/Value X"),
                prop!("prop 1" => "Prop 1/Value 2"),
                prop!("prop 2" => "Prop 2/Value 2"),
                blank!(),
                error!("error'd"),
                blank!("", end=LineEnding::None),
            ];
            let actual = section.items.into_iter()
                .map(|item| item.into_owned(SOURCE));
            assert_eq_iter!(actual, expected);
        }
        // Insert a new prop
        {
            let mut section = section.clone();
            let mut writer = SectionWriter::new(&mut section, SOURCE);
            writer.set("Prop 3", "Prop 3/Value X");
            let expected = [
                comment!(" First set"),
                prop!("Prop 0" => "Prop 0/Value 0"),
                prop!("Prop 1" => "Prop 1/Value 0"),
                prop!("Prop 2" => "Prop 2/Value 0"),
                blank!(),
                comment!(" Second set"),
                prop!("PROP 0" => "Prop 0/Value 1"),
                prop!("PROP 1" => "Prop 1/Value 1"),
                prop!("PROP 2" => "Prop 2/Value 1"),
                blank!(),
                comment!(" Third set"),
                prop!("prop 0" => "Prop 0/Value 2"),
                prop!("prop 1" => "Prop 1/Value 2"),
                prop!("prop 2" => "Prop 2/Value 2"),
                blank!(),
                error!("error'd"),
                prop!("Prop 3" => "Prop 3/Value X"),
                blank!("", end=LineEnding::None),
            ];
            let actual = section.items.into_iter()
                .map(|item| item.into_owned(SOURCE));
            assert_eq_iter!(actual, expected);
        }
    }
    
    #[test]
    fn section_writer_set_all_works() {
        let section = parse_section(SOURCE);
        // Update an existing prop
        {
            let mut section = section.clone();
            let mut writer = SectionWriter::new(&mut section, SOURCE);
            writer.set_all("Prop 0", "Prop 0/Value X");
            let expected = [
                comment!(" First set"),
                prop!("Prop 0" => "Prop 0/Value X"),
                prop!("Prop 1" => "Prop 1/Value 0"),
                prop!("Prop 2" => "Prop 2/Value 0"),
                blank!(),
                comment!(" Second set"),
                prop!("PROP 0" => "Prop 0/Value X"),
                prop!("PROP 1" => "Prop 1/Value 1"),
                prop!("PROP 2" => "Prop 2/Value 1"),
                blank!(),
                comment!(" Third set"),
                prop!("prop 0" => "Prop 0/Value X"),
                prop!("prop 1" => "Prop 1/Value 2"),
                prop!("prop 2" => "Prop 2/Value 2"),
                blank!(),
                error!("error'd"),
                blank!("", end=LineEnding::None),
            ];
            let actual = section.items.into_iter()
                .map(|item| item.into_owned(SOURCE));
            assert_eq_iter!(actual, expected);
        }
        // Insert a new prop
        {
            let mut section = section.clone();
            let mut writer = SectionWriter::new(&mut section, SOURCE);
            writer.set_all("Prop 3", "Prop 3/Value X");
            let expected = [
                comment!(" First set"),
                prop!("Prop 0" => "Prop 0/Value 0"),
                prop!("Prop 1" => "Prop 1/Value 0"),
                prop!("Prop 2" => "Prop 2/Value 0"),
                blank!(),
                comment!(" Second set"),
                prop!("PROP 0" => "Prop 0/Value 1"),
                prop!("PROP 1" => "Prop 1/Value 1"),
                prop!("PROP 2" => "Prop 2/Value 1"),
                blank!(),
                comment!(" Third set"),
                prop!("prop 0" => "Prop 0/Value 2"),
                prop!("prop 1" => "Prop 1/Value 2"),
                prop!("prop 2" => "Prop 2/Value 2"),
                blank!(),
                error!("error'd"),
                prop!("Prop 3" => "Prop 3/Value X"),
                blank!("", end=LineEnding::None),
            ];
            let actual = section.items.into_iter()
                .map(|item| item.into_owned(SOURCE));
            assert_eq_iter!(actual, expected);
        }
    }
    
    #[test]
    fn section_writer_replace_works() {
        let section = parse_section(SOURCE);
        // Replace an existing prop
        {
            let mut section = section.clone();
            let mut writer = SectionWriter::new(&mut section, SOURCE);
            let did_replace = writer.replace("Prop 0", "Prop 0/Value X");
            let expected = [
                comment!(" First set"),
                prop!("Prop 0" => "Prop 0/Value 0"),
                prop!("Prop 1" => "Prop 1/Value 0"),
                prop!("Prop 2" => "Prop 2/Value 0"),
                blank!(),
                comment!(" Second set"),
                prop!("PROP 0" => "Prop 0/Value 1"),
                prop!("PROP 1" => "Prop 1/Value 1"),
                prop!("PROP 2" => "Prop 2/Value 1"),
                blank!(),
                comment!(" Third set"),
                prop!("prop 0" => "Prop 0/Value X"),
                prop!("prop 1" => "Prop 1/Value 2"),
                prop!("prop 2" => "Prop 2/Value 2"),
                blank!(),
                error!("error'd"),
                blank!("", end=LineEnding::None),
            ];
            let actual = section.items.into_iter()
                .map(|item| item.into_owned(SOURCE));
            assert!(did_replace);
            assert_eq_iter!(actual, expected);
        }
        // Replace a non-existent prop
        {
            let mut section = section.clone();
            let expected = section.items.clone().into_iter()
                .map(|item| item.into_owned(SOURCE));
            let mut writer = SectionWriter::new(&mut section, SOURCE);
            let did_replace = writer.replace("Prop 3", "Prop 3/Value X");
            let actual = section.items.into_iter()
                .map(|item| item.into_owned(SOURCE));
            assert!(!did_replace);
            assert_eq_iter!(actual, expected);
        }
    }
    
    #[test]
    fn section_writer_replace_all_works() {
        let section = parse_section(SOURCE);
        // Replace an existing prop
        {
            let mut section = section.clone();
            let mut writer = SectionWriter::new(&mut section, SOURCE);
            let did_replace = writer.replace_all("Prop 0", "Prop 0/Value X");
            let expected = [
                comment!(" First set"),
                prop!("Prop 0" => "Prop 0/Value X"),
                prop!("Prop 1" => "Prop 1/Value 0"),
                prop!("Prop 2" => "Prop 2/Value 0"),
                blank!(),
                comment!(" Second set"),
                prop!("PROP 0" => "Prop 0/Value X"),
                prop!("PROP 1" => "Prop 1/Value 1"),
                prop!("PROP 2" => "Prop 2/Value 1"),
                blank!(),
                comment!(" Third set"),
                prop!("prop 0" => "Prop 0/Value X"),
                prop!("prop 1" => "Prop 1/Value 2"),
                prop!("prop 2" => "Prop 2/Value 2"),
                blank!(),
                error!("error'd"),
                blank!("", end=LineEnding::None),
            ];
            let actual = section.items.into_iter()
                .map(|item| item.into_owned(SOURCE));
            assert!(did_replace);
            assert_eq_iter!(actual, expected);
        }
        // Replace a non-existent prop
        {
            let mut section = section.clone();
            let expected = section.items.clone().into_iter()
                .map(|item| item.into_owned(SOURCE));
            let mut writer = SectionWriter::new(&mut section, SOURCE);
            let did_replace = writer.replace_all("Prop 3", "Prop 3/Value X");
            let actual = section.items.into_iter()
                .map(|item| item.into_owned(SOURCE));
            assert!(!did_replace);
            assert_eq_iter!(actual, expected);
        }
    }
    
    #[test]
    fn section_writer_unset_works() {
        let mut section = parse_section(SOURCE);
        let mut writer = SectionWriter::new(&mut section, SOURCE);
        writer.unset("Prop 0");
        let expected = [
            comment!(" First set"),
            prop!("Prop 1" => "Prop 1/Value 0"),
            prop!("Prop 2" => "Prop 2/Value 0"),
            blank!(),
            comment!(" Second set"),
            prop!("PROP 1" => "Prop 1/Value 1"),
            prop!("PROP 2" => "Prop 2/Value 1"),
            blank!(),
            comment!(" Third set"),
            prop!("prop 1" => "Prop 1/Value 2"),
            prop!("prop 2" => "Prop 2/Value 2"),
            blank!(),
            error!("error'd"),
            blank!("", end=LineEnding::None),
        ];
        let actual = section.items.into_iter()
            .map(|item| item.into_owned(SOURCE));
        assert_eq_iter!(actual, expected);
    }
    
    #[test]
    fn section_writer_iter_props_works() {
        let mut section = parse_section(SOURCE);
        let writer = SectionWriter::new(&mut section, SOURCE);
        
        let actual = HashMap::from_iter(writer.iter_props());
        let expected = HashMap::from([
            ("prop 0", "Prop 0/Value 2"),
            ("prop 1", "Prop 1/Value 2"),
            ("prop 2", "Prop 2/Value 2"),
        ]);
        assert_eq!(actual, expected);
    }
}
