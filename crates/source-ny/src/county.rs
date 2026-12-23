//! New York's 62 counties, spelled as the US Census spells them without the
//! word "County". The map joins on these names.

const COUNTIES: [&str; 62] = [
    "Albany",
    "Allegany",
    "Bronx",
    "Broome",
    "Cattaraugus",
    "Cayuga",
    "Chautauqua",
    "Chemung",
    "Chenango",
    "Clinton",
    "Columbia",
    "Cortland",
    "Delaware",
    "Dutchess",
    "Erie",
    "Essex",
    "Franklin",
    "Fulton",
    "Genesee",
    "Greene",
    "Hamilton",
    "Herkimer",
    "Jefferson",
    "Kings",
    "Lewis",
    "Livingston",
    "Madison",
    "Monroe",
    "Montgomery",
    "Nassau",
    "New York",
    "Niagara",
    "Oneida",
    "Onondaga",
    "Ontario",
    "Orange",
    "Orleans",
    "Oswego",
    "Otsego",
    "Putnam",
    "Queens",
    "Rensselaer",
    "Richmond",
    "Rockland",
    "St. Lawrence",
    "Saratoga",
    "Schenectady",
    "Schoharie",
    "Schuyler",
    "Seneca",
    "Steuben",
    "Suffolk",
    "Sullivan",
    "Tioga",
    "Tompkins",
    "Ulster",
    "Warren",
    "Washington",
    "Wayne",
    "Westchester",
    "Wyoming",
    "Yates",
];

/// Finds the county the text names, ignoring case, spaces and punctuation.
pub(crate) fn find_county(text: &str) -> Option<&'static str> {
    let wanted = letters(text);
    COUNTIES.into_iter().find(|name| letters(name) == wanted)
}

fn letters(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_and_punctuation_are_ignored() {
        assert_eq!(find_county("ST. LAWRENCE"), Some("St. Lawrence"));
        assert_eq!(find_county("st lawrence"), Some("St. Lawrence"));
        assert_eq!(find_county("NEW YORK"), Some("New York"));
        assert_eq!(find_county(" KINGS "), Some("Kings"));
    }

    #[test]
    fn other_text_is_not_a_county() {
        for text in ["OUT OF STATE", "Kings County", "Brooklyn", ""] {
            assert_eq!(find_county(text), None, "{text}");
        }
    }

    #[test]
    fn every_name_finds_itself() {
        for name in COUNTIES {
            assert_eq!(find_county(&name.to_uppercase()), Some(name));
        }
    }
}
