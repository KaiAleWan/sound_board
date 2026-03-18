//! # Sound Definition
//!
//! This module contains structs that are used to store and assign the metadata for 
//! sounds and images that are used to create the sound tiles in the frontend.
//! The methods used here ensure that the submitted paths are valid and can be used.

pub mod db;
pub mod errors;

use errors::FileError;
use std::path::PathBuf;
use std::fmt;
use std::fmt::{Display, Formatter};
use serde::{Serialize, Deserialize};



/// Struct to store the most general metadata related to a sound.
/// The paths that are described here are being processed by the frontend to generate the tiles
/// that play a sound.
#[derive(Debug, Serialize, Deserialize)]
pub struct SoundDefinition {
    /// Name of the sound
    name: String, 
    /// sort_order of the SoundDefinition in the Database
    sort_order: i64,
    /// Category of the SoundDefinition (user-defined)
    category: String,
    /// Name of the sound file
    sound_file: String,
    /// Optional: Name to an icon for the tile
    image_file: String,

}

impl SoundDefinition {
    ///Constructs a new `SoundDefinition`
    /// 
    /// # Arguments
    /// * name (`&str`) - Name of the struct
    /// * sound_file (`&str`) - Name of the sound file.
    /// * image_file (`Option<&str>`) - Optional: Name of an icon for the sound tile.
    pub fn new(name: &str, sort_order: i64, sound_file: &str, category: &str, image_file: &str) -> Result<Self, FileError> {
        // Confirm the submitted sound file can be used
        Self::check_path(sound_file, "sound")?; 
        // Confirm the submitted image file can be used if it is submitted
        if !image_file.is_empty() {
            Self::check_path(image_file, "image")?;  
        } 
        Ok(SoundDefinition { 
            name: name.to_string(), 
            sort_order,
            category: String::from(category),
            sound_file: String::from(sound_file), 
            image_file: String::from(image_file)
        })
    }

    /// Returns a reference to the SoundDefinition name
    pub fn get_name(&self) -> &str {
        &self.name
    }

    /// Returns a copy to the SoundDefinition sort_order
    pub fn get_sort_order(&self) -> i64 {
        self.sort_order
    }

    /// Returns a reference to the SoundDefinition category
    pub fn get_category(&self) -> &str {
        &self.category
    }    

    /// Returns a reference to the SoundDefinition sound_file
    pub fn get_sound_file(&self) -> &str {
        &self.sound_file
    }

    /// Returns a reference to the SoundDefinition image_file
    pub fn get_image_file(&self) -> &str {
        &self.image_file
    }

    /// Returns `true` if the image_file field is populated
    pub fn has_image_file(&self) -> bool {
        self.get_image_file().is_empty()
    }

    /// Checks whether the suggested sound file uses a valid file extension (as defined in `VALID_SOUND_FILE_TYPES`)
    fn is_valid_sound_file(file_name: &str) -> bool {
        let file_extension: Vec<&str> = file_name.split(".").collect();
        crate::VALID_SOUND_FILE_TYPES.contains(file_extension.get(1).unwrap_or(&""))
    }

    /// Checks whether the suggested image file uses a valid file extension (as defined in `VALID_IMAGE_FILE_TYPES`)
    fn is_valid_image_file(file_name: &str) -> bool {
        let file_extension: Vec<&str> = file_name.split(".").collect();
        crate::VALID_IMAGE_FILE_TYPES.contains(file_extension.get(1).unwrap_or(&""))
    }    

    /// Performs several checks to confirm a submitted file can be used
    pub fn check_path(test_path: &str, file_type: &str) -> Result<(), FileError> {
        if file_type.eq("sound") && test_path.is_empty() {
            return Err(FileError::CannotBeEmpty);
        }
        let path = PathBuf::from(test_path);
        if let Some(file_name) = path.file_name() {
            if file_type.eq("sound") {
                if !Self::is_valid_sound_file(file_name.to_str().unwrap_or("")) {
                    return Err(FileError::InvalidFileType(String::from(file_name.to_str().unwrap())));
                }
            } else if !Self::is_valid_image_file(file_name.to_str().unwrap_or("")) {
                return Err(FileError::InvalidFileType(String::from(file_name.to_str().unwrap())));
            }
        } else if !test_path.is_empty() {
            return Err(FileError::NotAFile(test_path.to_string()));  
        }
        Ok(())
    }

    /// Sets a new value to the `name` field
    pub fn set_name(&mut self, name: &str) {
        self.name = name.to_string();
    }

    /// Attempts to set a new value to the `sound_file` field.
    /// The method checks whether the file uses one of the expected file extensions (defined in `VALID_SOUND_FILE_TYPES`).
    /// If not, the method will return an Error variant containing a String to describe the issue. 
    /// The `sound_file` field will not be modified in this case.
    pub fn set_sound_file(&mut self, sound_file: &str) -> Result<(), FileError> {
        Self::check_path(sound_file, "sound")?;
        self.sound_file = sound_file.to_string();
        Ok(())
    }

    /// Attempts to set a new value to the `image_file` field.
    /// The method checks whether the file uses one of the expected file extensions (defined in `VALID_SOUND_FILE_TYPES`).
    /// If not, the method will return an Error variant containing a String to describe the issue. 
    /// The `sound_file` field will not be modified in this case.   
    pub fn set_image_file(&mut self, image_file: &str) -> Result<(), FileError> {
        Self::check_path(image_file, "image")?;
        self.image_file = image_file.to_string();
        Ok(())
    }
}

impl Display for SoundDefinition {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "Name: {}\nSound Location: {}\nImage Location: {}", self.name, self.sound_file, self.image_file)
    }
}