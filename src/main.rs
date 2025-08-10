use reqwest::Error;
use serde::Deserialize;
use std::env;

#[derive(Debug, Deserialize)]
pub struct Phonetic {
    pub text: Option<String>,
    pub audio: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Definition {
    pub definition: String,
    pub example: Option<String>,
    pub synonyms: Vec<String>,
    pub antonyms: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Meaning {
    #[serde(rename = "partOfSpeech")]
    pub part_of_speech: String,
    pub definitions: Vec<Definition>,
}

#[derive(Debug, Deserialize)]
pub struct WordEntry {
    pub word: String,
    pub phonetic: Option<String>,
    pub phonetics: Vec<Phonetic>,
    pub origin: Option<String>,
    pub meanings: Vec<Meaning>,
}

fn print_help() {
    println!("Usage: rmeaning WORD\n\tWORD - word to lookup definition of.");
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        print_help();
        return Ok(());
    }
    if args[1] == "-h" {
        print_help();
        return Ok(());
    }
    let json: Vec<WordEntry> = reqwest::get(format!(
        "https://api.dictionaryapi.dev/api/v2/entries/en/{}",
        args[1]
    ))
    .await?
    .json()
    .await?;
    if let Some(entry) = json.first() {
        println!("Word: {}", entry.word);
        if let Some(phonetic) = entry.phonetic.as_ref() {
            println!("Phonetic: {}", phonetic);
        }
        if let Some(origin) = entry.origin.as_ref() {
            println!("Origin: {}", origin);
        }
        for meaning in &entry.meanings {
            println!("Meaning\n\tPart of speech: {}", meaning.part_of_speech);
            for def in &meaning.definitions {
                println!("\tDefinition: {}", def.definition);
                if let Some(example) = &def.example {
                    println!("\tExample: {}", example);
                }
                if def.synonyms.len() > 0 {
                    print!("\tSynonyms: ");
                    for ex in &def.synonyms {
                        print!("{}, ", ex);
                    }
                    print!("\n");
                }
                if def.antonyms.len() > 0 {
                    print!("\tAntonyms: ");
                    for ex in &def.antonyms {
                        print!("{}, ", ex);
                    }
                    print!("\n");
                }
            }
            println!();
        }
    } else {
        println!("Server did not respond or no such word exists");
    }
    Ok(())
}
