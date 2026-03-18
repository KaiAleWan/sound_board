pub mod sound_definition;
use sound_definition::SoundDefinition;
use sound_definition::db::Database;
use sound_definition::errors::DatabaseError;
use std::{fs, io};
use std::ffi::OsString;

/// Stores valid file extensions for sound files
const VALID_SOUND_FILE_TYPES: [&str; 2] = ["mp3", "ogg"];
/// Stores valid file extensions for image files (icons)
const VALID_IMAGE_FILE_TYPES: [&str; 3] = ["png", "jpg", "jpeg"];

pub fn initialize_database(path: &str) -> Database {
    Database::open(path).expect("The Database could not be opened.")
}

pub fn update_sound(
    db: &mut Database, 
    sound_name: &str, 
    new_name: Option<&str>, 
    new_category: Option<&str>,
    new_sound_file: Option<&str>, 
    new_image_file: Option<&str>
) -> Result<(), DatabaseError> {
    if let Some(new_name) = new_name {
        db.update_sound_name(sound_name, new_name)?;
    }
    if let Some(new_category) = new_category {
        db.update_sound_category(sound_name, new_category)?;
    }    
    if let Some(new_sound_file) = new_sound_file {
        db.update_sound_song_file(sound_name, new_sound_file)?;
    }    
    if let Some(new_image_file) = new_image_file {
        db.update_sound_image_file(sound_name, new_image_file)?;
    }        
    Ok(())
}

fn list_directory_files(path: &str) -> Result<Vec<OsString>, std::io::Error> {
    let entries = fs::read_dir(path)?
        .map(|res| res.map(|e| e.file_name()))
        .collect::<Result<Vec<_>, io::Error>>()?;       
    Ok(entries)
}

pub fn update_sound_list(db: &mut Database, path: &str) -> Result<(), DatabaseError> {
    let files = list_directory_files(path);
    if let Err(e) = files {
        return Err(DatabaseError::IOError(e.to_string()));
    }
    for filename in files.unwrap() {
        if !db.sound_file_exists(filename.to_str().unwrap_or("")) {
            let order = db.get_row_number() + 1;
            let sound = SoundDefinition::new(
                filename.to_str().unwrap_or(""), 
                order, 
                filename.to_str().unwrap_or(""),
                "",
                ""
            );
            if let Ok(sound) = sound && let Err(e) = db.insert_sound(&sound) {
                return Err(DatabaseError::FileError(e.to_string()));
            }
        }
    }
    Ok(())
}

pub fn list_image_files(path: &str) -> Result<Vec<OsString>, std::io::Error>  {
    list_directory_files(path)
}

pub fn clean_up_database(db: &mut Database, path: &str) -> Result<(), DatabaseError>  {
    let files = list_directory_files(path);
    if let Err(e) = files {
        return Err(DatabaseError::IOError(e.to_string()));
    }
    let entries = db.list_sounds();
    if let Err(e) = entries {
        return Err(DatabaseError::QueryError(e.to_string()))
    }
    let files = files.unwrap();
    for sound in entries.unwrap() {
        let sound_file = OsString::from(sound.get_sound_file());
        if !files.contains(&sound_file) {
            db.remove_sound(sound.get_name())?;
        }
    }
    Ok(())
}

pub fn list_sound_categories(db: &Database) -> Result<Vec<String>, DatabaseError> {
    let mut output: Vec<String> = vec![];
    match db.list_sounds() {
        Ok(list) => {
            for sound in list {
                let category = sound.get_category().to_string();
                if !output.contains(&category) {
                    output.push(category);
                }
            }
            Ok(output)
        },
        Err(e) => Err(DatabaseError::QueryError(e.to_string())),
    }
}

pub fn return_database_sounds(db: &mut Database) -> Result<Vec<SoundDefinition>, DatabaseError> {
    match db.list_sounds() {
        Ok(sounds) => Ok(sounds),
        Err(e) =>Err(DatabaseError::QueryError(e.to_string())),
    }
}

pub fn return_database_sounds_in_category(db: &Database, category: &str) -> Result<Vec<SoundDefinition>, DatabaseError> {
    let mut output: Vec<SoundDefinition> = vec![];
    if let Err(e) = db.list_sounds() {
        return Err(DatabaseError::QueryError(e.to_string()));
    } else {
        for sound in db.list_sounds().unwrap() {
            if sound.get_category().eq(category) {
                output.push(sound);
            }
        }
    }
    if output.is_empty() {
        return Err(DatabaseError::UnkownCategory(category.to_string()));
    }
    Ok(output)
}

// Section for unit tests
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use serial_test::serial; 

    fn create_test_sound_definition() -> SoundDefinition {
        SoundDefinition::new(
            "test", 
            1,
            "test_sound.ogg",
            "test sound",
            ""
        ).unwrap()
    }

    fn connect_to_test_database() -> Database {
        // Create the database in the memory only
        let data_base = Database::open(":memory:");
        data_base.expect("Database should exist")
    }

    #[test]
    #[serial]
    fn can_list_files() -> Result<(), std::io::Error> {
        let entries = fs::read_dir("test_files/sounds")?
            .map(|res| res.map(|e| e.file_name()))
            .collect::<Result<Vec<_>, io::Error>>()?;     
        println!("{:?}", entries);
        Ok(())   
    }

    #[test]
    #[serial]
    fn can_insert_to_database() {
        let database = connect_to_test_database();
        let sound = create_test_sound_definition();  
        println!("\n[can_insert_to_database] Before: {:?}", database.list_sounds());
        let result = database.insert_sound(&sound);
        println!("[can_insert_to_database] After: {:?}", database.list_sounds());
        assert_eq!(result.is_ok(), true);
    }

    #[test]
    #[serial]
    fn can_delete_from_database() {
        let database = connect_to_test_database();
        let sound = create_test_sound_definition();  
        println!("\n[can_delete_from_database] Before: {:?}", database.list_sounds());
        let _ = database.insert_sound(&sound);
        println!("[can_delete_from_database] After: {:?}", database.list_sounds());
        let deletion_result1 = database.remove_sound(sound.get_name());
        println!("[can_delete_from_database] Final: {:?}", database.list_sounds());
        let deletion_result2 = database.remove_sound(sound.get_name());
        // First deletion was successful
        assert_eq!(deletion_result1.is_ok(), true);
        // The second deletion is not possible and ends with an error
        assert_eq!(deletion_result2.is_ok(), false);
    }

    #[test]
    #[serial]
    fn can_update_sound_name() {
        let mut database = connect_to_test_database();
        let sound = create_test_sound_definition();   
        let _ = database.insert_sound(&sound);
        println!("\n[can_update_sound_name] Before: {:?}", database.list_sounds());       
        let result = database.update_sound_name(sound.get_name(), "updated_test");
        println!("[can_update_sound_name] After: {:?}", database.list_sounds());
        // The name was changed
        assert_eq!(result.is_ok(), true);
    }

    #[test]
    #[serial]
    fn can_update_sound_song_path() {
        let mut database = connect_to_test_database();
        let sound = create_test_sound_definition();   
        let _ = database.insert_sound(&sound);
        println!("\n[can_update_sound_song_path] Before: {:?}", database.list_sounds());       
        let result = database.update_sound_song_file(sound.get_name(), "test_sound.mp3");
        println!("[can_update_sound_song_path] After: {:?}", database.list_sounds());
        // The path was changed
        assert_eq!(result.is_ok(), true);
    }

    #[test]
    #[serial]
    fn can_update_sound_image_path() {
        let mut database = connect_to_test_database();
        let sound = create_test_sound_definition();   
        let _ = database.insert_sound(&sound);
        println!("\n[can_update_sound_image_path] Before: {:?}", database.list_sounds());       
        let result = database.update_sound_image_file(sound.get_name(), "test_icon.png");
        println!("[can_update_sound_image_path] After: {:?}", database.list_sounds());
        // The path was changed
        assert_eq!(result.is_ok(), true);
    }

    #[test]
    #[serial]
    fn can_check_if_sound_file_exists() {
        let database = connect_to_test_database();
        let sound = create_test_sound_definition();   
        let _ = database.insert_sound(&sound); 
        println!("[can_check_if_sound_file_exists] {:?}", database.list_sounds());     
        assert_eq!(database.sound_file_exists("test_sound.ogg"), true); 
    }

    #[test]
    #[serial]
    fn it_automatically_adds_sound_files() {
        let mut database = connect_to_test_database();
        println!("[it_automatically_adds_sound_files] Before: {:?}", database.list_sounds());  
        let result = update_sound_list(&mut database, "test_files/sounds");
        println!("[it_automatically_adds_sound_files] After: {:?}", database.list_sounds());  
        assert_eq!(result.is_ok(), true); 
    }

    #[test]
    #[serial]
    fn it_automatically_cleans_up_sound_files() {
        let mut database = connect_to_test_database();
        let sound = create_test_sound_definition();   
        let _ = database.insert_sound(&sound);         
        println!("[it_automatically_cleans_up_sound_files] Before: {:?}", database.list_sounds());  
        let result = clean_up_database(&mut database, "./");
        println!("[it_automatically_cleans_up_sound_files] After: {:?}", database.list_sounds());  
        assert_eq!(result.is_ok(), true); 
    }    

    #[test]
    fn finds_db_matches() {
        let database = connect_to_test_database();
        let sound = create_test_sound_definition();   
        let _ = database.insert_sound(&sound);     

        let files = list_directory_files("test_files/sounds");
        let entries = database.list_sounds();

        let files = files.unwrap();
        for file in &files {
            println!("{:?}", file);
        }
        for sound in entries.unwrap() {
            let sound_file = OsString::from(sound.get_sound_file());
            if !files.contains(&sound_file) {
                println!("file not found: {:?}", sound_file);
            } else {
                println!("file found: {:?}", sound_file);
            }
        }
    }
}

