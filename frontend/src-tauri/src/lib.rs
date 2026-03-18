use backend::sound_definition::db::Database;
use backend::sound_definition::SoundDefinition;
use backend::{
    clean_up_database, 
    initialize_database, 
    update_sound_list, 
    update_sound, 
    list_image_files, 
    list_sound_categories,
    return_database_sounds,
    return_database_sounds_in_category,
};

const SOUND_FILE_LOCATION: &str = "../src/assets/sounds";
const IMAGE_FILE_LOCATION: &str = "../src/assets/images";
const DATABASE_LOCATION: &str = "../src/assets/db/sound_definitions.db";

fn update_database(database: &mut Database) -> Result<(), String> {
    // Remove deleted sounds
    if let Err(e) = clean_up_database(database, SOUND_FILE_LOCATION) {
        return Err(e.to_string());
    }      
    // Include newly added sounds
    if let Err(e) = update_sound_list(database, SOUND_FILE_LOCATION) {
        return Err(e.to_string());
    }
    Ok(())
}

#[tauri::command]
fn list_database_contents() -> Result<Vec<SoundDefinition>, String> {
    let mut database = initialize_database(DATABASE_LOCATION);
    if let Err(e) = update_database(&mut database) {
        return Err(e.to_string());
    }
    match database.list_sounds() {
        Ok(sound_list) => Ok(sound_list),
        Err(e) => Err(e.to_string())
    }
}

#[tauri::command]
fn list_database_contents_by_category(category: &str) -> Result<Vec<SoundDefinition>, String> {
    let mut database = initialize_database(DATABASE_LOCATION);
    if let Err(e) = update_database(&mut database) {
        return Err(e.to_string());
    }
    match return_database_sounds_in_category(&database, category) {
        Ok(sound_list) => Ok(sound_list),
        Err(e) => Err(e.to_string())
    }
}

#[tauri::command]
fn get_sound(name: &str) -> Result<Vec<SoundDefinition>, String> {
    let mut database = initialize_database(DATABASE_LOCATION);
    match return_database_sounds(&mut database) {
        Ok(sounds) => {
            Ok(sounds.into_iter()
                     .filter(|s| s.get_name().eq(name))
                     .collect()
            )
        },
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
fn get_image_files() -> Result<Vec<String>, String> {
    match list_image_files(IMAGE_FILE_LOCATION) {
        Ok(files) => {
            Ok(files.into_iter()
                    .map(|f|f.into_string().unwrap_or(String::from("UNREADABLE FILE")))
                    .collect()
            )
        },
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
fn get_sound_categories() -> Result<Vec<String>, String> {
    let database = initialize_database(DATABASE_LOCATION);
    match list_sound_categories(&database) {
        Ok(files) => Ok(files),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
fn update_existing_sound_name(sound_name: &str, new_name: &str) -> Result<(), String> {
    let mut database = initialize_database(DATABASE_LOCATION);
    if let Err(e) = update_sound(&mut database, sound_name, Some(new_name), None, None, None) {
        Err(e.to_string())
    } else {
        Ok(())
    } 
}

#[tauri::command]
fn update_existing_sound_category(sound_name: &str, new_category: &str) -> Result<(), String> {
    let mut database = initialize_database(DATABASE_LOCATION);
    if let Err(e) = update_sound(&mut database, sound_name, None, Some(new_category), None, None) {
        Err(e.to_string())
    } else {
        Ok(())
    } 
}

#[tauri::command]
fn update_existing_sound_image(sound_name: &str, new_image_file: &str) -> Result<(), String> {
    let mut database = initialize_database(DATABASE_LOCATION);
    if let Err(e) = update_sound(&mut database, sound_name, None, None, None, Some(new_image_file)) {
        Err(e.to_string())
    } else {
        Ok(())
    } 
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(
            tauri::generate_handler![
                list_database_contents,
                list_database_contents_by_category,
                get_sound,
                get_image_files,
                get_sound_categories,
                update_existing_sound_name,
                update_existing_sound_category,
                update_existing_sound_image,
            ]
        )
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
