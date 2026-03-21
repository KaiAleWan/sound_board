//! # frontend
//!
//! This library imports the backend functionality to wrap it into Tauri commands
//! which are then used to run the GUI.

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

// Functions to derive paths to the assets in resources
use tauri::Manager;
use tauri::path::BaseDirectory;

/// Generates a String with the resolved path to the main Database in resources/db/sound_definitions.db.
/// The function requires an active AppHandle and is therefore called by the frontend index.js file.
/// The resolved values is then send back to lib.rs where it can be used to define the location of the file.
/// 
/// # Returns
/// Result<String, String> - A String with the path to resources/db/sound_definitions.db or a String with an error message.
#[tauri::command]
fn get_db_path(handle: tauri::AppHandle) -> Result<String, String>  {
    let db_path = handle.path().resolve("resources/db/sound_definitions.db", BaseDirectory::Resource)
        .map_err(|e| e.to_string())?;
    // Strip the \\?\ prefix on Windows
    let db_path = db_path.to_string_lossy().into_owned();
    let db_path = if let Some(stripped) = db_path.strip_prefix(r"\\?\") {
        stripped.to_string()
    } else {
        db_path
    };
    Ok(db_path)
}

/// Generates a String with the resolved path to the sound files in resources/sounds.
/// The function requires an active AppHandle and is therefore called by the frontend index.js file.
/// The resolved values is then send back to lib.rs where it can be used to define the location of the file.
/// 
/// # Returns
/// Result<String, String> - A String with the path to resources/sounds or a String with an error message.
#[tauri::command]
fn get_sounds_path(handle: tauri::AppHandle) -> Result<String, String>  {
    let sound_path = handle.path().resolve("resources/sounds/", BaseDirectory::Resource)
        .map_err(|e| e.to_string())?;
    // Strip the \\?\ prefix on Windows
    let sound_path = sound_path.to_string_lossy().into_owned();
    let sound_path = if let Some(stripped) = sound_path.strip_prefix(r"\\?\") {
        stripped.to_string()
    } else {
        sound_path
    };
    Ok(sound_path)
}

/// Generates a String with the resolved path to the sound files in resources/images.
/// The function requires an active AppHandle and is therefore called by the frontend index.js file.
/// The resolved values is then send back to lib.rs where it can be used to define the location of the file.
/// 
/// # Returns
/// Result<String, String> - A String with the path to resources/images or a String with an error message.
#[tauri::command]
fn get_images_path(handle: tauri::AppHandle) -> Result<String, String>  {
    let images_path = handle.path().resolve("resources/images/", BaseDirectory::Resource)
        .map_err(|e| e.to_string())?;
    // Strip the \\?\ prefix on Windows
    let images_path = images_path.to_string_lossy().into_owned();
    let images_path = if let Some(stripped) = images_path.strip_prefix(r"\\?\") {
        stripped.to_string()
    } else {
        images_path
    };
    Ok(images_path)
}

/// Updates the Database with the files that are currently present in `resources/sounds`.
/// Sound files that were deleted are also removed from the database and new sound files are
/// being added.
/// New sound files use their filename to populate the `name` column and can be updated manually
/// through the GUI.
/// The parameters are set automatically by the frontend GUI and should point to 
/// point to resources/db/sound_definitions.db and resources/sounds respectivly.
fn update_database(database: &mut Database, sound_file_location: &str) -> Result<(), String> {
    // Remove deleted sounds
    if let Err(e) = clean_up_database(database, sound_file_location) {
        return Err(e.to_string());
    }      
    // Include newly added sounds
    if let Err(e) = update_sound_list(database, sound_file_location) {
        return Err(e.to_string());
    }
    Ok(())
}

/// Returns a list of Sounds stored in a Database.
/// The database_location and sound_file_location are populated by the frontend and
/// should point to resources/db/sound_definitions.db and resources/sounds respectivly.
/// 
/// # Parameters
/// * database_location: &str - Path to sound_definitions.db
/// * sound_file_location :&str - Path to resources/sounds
/// 
/// # Returns
/// Result<Vec<SoundDefinition>, String> - A Vector with all SoundDefinitions that match the category or a String with an error message
#[tauri::command]
fn list_database_contents(database_location: &str, sound_file_location: &str) -> Result<Vec<SoundDefinition>, String> {
    let mut database = initialize_database(database_location);
    if let Err(e) = update_database(&mut database, sound_file_location) {
        return Err(e.to_string());
    }
    match database.list_sounds() {
        Ok(sound_list) => Ok(sound_list),
        Err(e) => Err(e.to_string())
    }
}

/// Returns a list of Sounds stored in a Database that match the queried category.
/// The database_location and sound_file_location are populated by the frontend and
/// should point to resources/db/sound_definitions.db and resources/sounds respectivly.
/// 
/// # Parameters
/// * database_location: &str - Path to sound_definitions.db
/// * sound_file_location :&str - Path to resources/sounds
/// * category: &str - Filter category
/// 
/// # Returns
/// Result<Vec<SoundDefinition>, String> - A Vector with all SoundDefinitions that match the category or a String with an error message
#[tauri::command]
fn list_database_contents_by_category(database_location: &str, sound_file_location: &str, category: &str) -> Result<Vec<SoundDefinition>, String> {
    let mut database = initialize_database(database_location);
    if let Err(e) = update_database(&mut database, sound_file_location) {
        return Err(e.to_string());
    }
    match return_database_sounds_in_category(&database, category) {
        Ok(sound_list) => Ok(sound_list),
        Err(e) => Err(e.to_string())
    }
}

/// Returns a SoundDefition from the database.
/// The database_location is populated by the frontend and should point to
/// resources/db/sound_definitions.db.
/// 
/// # Parameters
/// * database_location: &str - Path to sound_definitions.db
/// * name: &str - Name of the SoundDefinition
/// 
/// # Returns
/// Result<Vec<SoundDefinition>, String> - A Vector with all SoundDefinitions that match the name or a String with an error message
/// 
/// # Note
/// The SQL query returns its results in a Vector but it is expected that it contains always a single SoundDefinition
#[tauri::command]
fn get_sound(database_location: &str, name: &str) -> Result<Vec<SoundDefinition>, String> {
    let mut database = initialize_database(database_location);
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

/// Returns a list of available image files stored in the resources.
/// The image_file_location is populated by the frontend and should point 
/// to resources/images.
/// 
/// # Parameters
/// * image_file_location: &str - Path to resources/images
/// 
/// # Returns
/// Result<Vec<String>, String> - A Vector with the name of all present images files or a String with an error message
#[tauri::command]
fn get_image_files(image_file_location: &str) -> Result<Vec<String>, String> {
    match list_image_files(image_file_location) {
        Ok(files) => {
            Ok(files.into_iter()
                    .map(|f|f.into_string().unwrap_or(String::from("UNREADABLE FILE")))
                    .collect()
            )
        },
        Err(e) => Err(e.to_string()),
    }
}

/// Returns a list of all sound categories defined in the database.
/// The database_location is populated by the frontend and should point to
/// resources/db/sound_definitions.db.
/// 
/// # Parameters
/// * database_location: &str - Path to sound_definitions.db
/// 
/// # Returns
/// Result<Vec<String>, String> - A Vector with the name of all used categories or a String with an error message
#[tauri::command]
fn get_sound_categories(database_location: &str) -> Result<Vec<String>, String> {
    let database = initialize_database(database_location);
    match list_sound_categories(&database) {
        Ok(files) => Ok(files),
        Err(e) => Err(e.to_string()),
    }
}

/// Changes the name of a SoundDefinition stored in the database.
/// The database_location is populated by the frontend and should point to
/// resources/db/sound_definitions.db.
/// 
/// # Parameters
/// * database_location: &str - Path to sound_definitions.db
/// * sound_name: &str - Original name of the SoundDefinition
/// * new_name: &str - New name of the SoundDefinition
/// 
/// # Returns
/// Result<(), String> - Nothing or a String with an error message
#[tauri::command]
fn update_existing_sound_name(database_location: &str, sound_name: &str, new_name: &str) -> Result<(), String> {
    let mut database = initialize_database(database_location);
    if let Err(e) = update_sound(&mut database, sound_name, Some(new_name), None, None, None) {
        Err(e.to_string())
    } else {
        Ok(())
    } 
}

/// Changes the category of a SoundDefinition stored in the database.
/// The database_location is populated by the frontend and should point to
/// resources/db/sound_definitions.db.
/// 
/// # Parameters
/// * database_location: &str - Path to sound_definitions.db
/// * sound_name: &str - Original name of the SoundDefinition
/// * new_category: &str - New category of the SoundDefinition
/// 
/// # Returns
/// Result<(), String> - Nothing or a String with an error message
#[tauri::command]
fn update_existing_sound_category(database_location: &str, sound_name: &str, new_category: &str) -> Result<(), String> {
    let mut database = initialize_database(database_location);
    if let Err(e) = update_sound(&mut database, sound_name, None, Some(new_category), None, None) {
        Err(e.to_string())
    } else {
        Ok(())
    } 
}

/// Changes the image file name linked to a SoundDefinition stored in the database.
/// The database_location is populated by the frontend and should point to
/// resources/db/sound_definitions.db.
/// 
/// # Parameters
/// * database_location: &str - Path to sound_definitions.db
/// * sound_name: &str - Original name of the SoundDefinition
/// * new_image_file: &str - New image file name used for the SoundDefinition
/// 
/// # Returns
/// Result<(), String> - Nothing or a String with an error message
#[tauri::command]
fn update_existing_sound_image(database_location: &str, sound_name: &str, new_image_file: &str) -> Result<(), String> {
    let mut database = initialize_database(database_location);
    if let Err(e) = update_sound(&mut database, sound_name, None, None, None, Some(new_image_file)) {
        Err(e.to_string())
    } else {
        Ok(())
    } 
}

/// Combines the Tauri commands and plugins to build the code to run the app.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Plugin to open the main window
        .plugin(tauri_plugin_opener::init())
        // Plugin to handle external files
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(
            tauri::generate_handler![
                // Getter functions
                list_database_contents,
                list_database_contents_by_category,
                get_sound,
                get_image_files,
                get_sound_categories,
                // Setter functions
                update_existing_sound_name,
                update_existing_sound_category,
                update_existing_sound_image,
                // Generate the paths to resources
                get_db_path,
                get_sounds_path,
                get_images_path,
            ]
        )
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
