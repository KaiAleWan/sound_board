use rusqlite::{Connection, Result};
use crate::sound_definition::SoundDefinition;
use super::errors::DatabaseError;


/// Creates a struct that stores the connection to a rusqlite / SQLite database
/// used to store SoundDefinitions.
#[derive(Debug)]
pub struct Database {
    /// Connector to the rusqlite (SQLite) database
    conn: Connection,
}

impl Database {
    /// Initializes the DataBase and opens a connection with it.
    /// The function creates the DataBase at the submitted path 
    /// if it does not exist yet.
    pub fn open(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS sound_definitions (
                name TEXT NOT NULL UNIQUE,
                sort_order INTEGER,
                category TEXT,
                sound_file TEXT NOT NULL,
                image_file TEXT
            )",
            [],
        )?;
        Ok(Self { conn })
    }

    /// Checks whether the Database already contains a row with the
    /// submitted name. Note that names are expected to be unique to act as key.
    /// 
    /// # Returns
    /// * `true` if a row with the submitted name already exists
    pub fn name_exists(&self, name: &str) -> bool {
        let query = String::from("SELECT name FROM sound_definitions WHERE name='") + name + "'";
        let result = self.conn.query_row(
            &query, 
            [], 
            |row| row.get::<_, String>(0));
        result.is_ok()
    }

    /// Checks whether the Database already contains a row with the
    /// submitted sound file.
    /// 
    /// # Returns
    /// * `true` if a row with the submitted sound filename already exists
    pub fn sound_file_exists(&self, name: &str) -> bool {
        let query = String::from("SELECT name FROM sound_definitions WHERE sound_file='") + name + "'";
        let result = self.conn.query_row(
            &query, 
            [], 
            |row| row.get::<_, String>(0));
        result.is_ok()
    }    

    /// Uses the reference to a SoundDefinition to create a new row within the DataBase.
    /// The method breaks the reference down to its individual parts to populate the columns
    /// in the new row.
    /// Before that, it checks whether the name has already been used and rejects the process if so.
    pub fn insert_sound(&self, sound: &SoundDefinition) -> Result<i64, DatabaseError> {
        if !self.name_exists(sound.get_name()) {
            if let Err(e) = self.conn.execute(
                "INSERT INTO sound_definitions (name, sort_order, category, sound_file, image_file)
                VALUES (?1, ?2, ?3, ?4, ?5)",
                (&sound.get_name(), &sound.get_sort_order(), &sound.get_category(), sound.get_sound_file(), sound.get_image_file()),
            ) {
                Err(DatabaseError::QueryError(e.to_string()))
            } else {
                Ok(self.conn.last_insert_rowid())
            }
        } else {
            Err(DatabaseError::EntryExists(sound.get_name().to_string()))
        }
    }

    /// Removes an existing row from the DataBase. It uses the name value to identify
    /// the row which should be deleted.
    pub fn remove_sound(&self, sound_name: &str) -> Result<(), DatabaseError> {
        if self.name_exists(sound_name) {
            let query = String::from("DELETE FROM sound_definitions WHERE name='") + sound_name + "'";
            if let Err(e) = self.conn.execute(
                &query,
                [],
            ) {
                Err(DatabaseError::QueryError(e.to_string()))
            } else {
                Ok(())
            }  
        } else {
            Err(DatabaseError::EntryDoesNotExist(sound_name.to_string()))
        }
    }    

    /// Updates the name in an existing row. The method verifies that the new name is not already in use
    /// before performing the change.
    pub fn update_sound_name(&mut self, sound_name: &str, new_name: &str) -> Result<(), DatabaseError> {
        if !self.name_exists(sound_name) {
            return Err(DatabaseError::EntryDoesNotExist(sound_name.to_string()))
        }
        if self.name_exists(new_name) {
            return Err(DatabaseError::EntryExists(new_name.to_string()));
        }
        if let Err(e) = self.conn.execute(
            "UPDATE sound_definitions
            SET name = ?1
            WHERE name = ?2",
            (new_name, sound_name),
        ) {
            Err(DatabaseError::QueryError(e.to_string()))
        } else {
            Ok(())
        }   
    }

    /// Updates the sort_order in an existing row.
    pub fn update_sound_sort_order(&mut self, sound_name: &str, new_sort_order: u32) -> Result<(), DatabaseError> {
        if !self.name_exists(sound_name) {
            return Err(DatabaseError::EntryDoesNotExist(sound_name.to_string()))
        }
        if let Err(e) = self.conn.execute(
            "UPDATE sound_definitions
            SET sort_order = ?1
            WHERE name = ?2",
            (new_sort_order, sound_name),
        ) {
            Err(DatabaseError::QueryError(e.to_string()))
        } else {
            Ok(())
        }   
    }    

    /// Updates the category in an existing row.
    pub fn update_sound_category(&mut self, sound_name: &str, new_category: &str) -> Result<(), DatabaseError> {
        if !self.name_exists(sound_name) {
            return Err(DatabaseError::EntryDoesNotExist(sound_name.to_string()))
        }
        if let Err(e) = self.conn.execute(
            "UPDATE sound_definitions
            SET category = ?1
            WHERE name = ?2",
            (new_category, sound_name),
        ) {
            Err(DatabaseError::QueryError(e.to_string()))
        } else {
            Ok(())
        }   
    }    

    /// Updates the song_file in an existing row. The method verifies the new path is valid before performing
    /// the change. 
    pub fn update_sound_song_file(&mut self, sound_name: &str, new_path: &str) -> Result<(), DatabaseError> {
        if  let Err(e) = SoundDefinition::check_path (new_path, "sound") {
            return Err(DatabaseError::FileError(e.to_string()));
        }
        if let Err(e) = self.conn.execute(
            "UPDATE sound_definitions
            SET sound_file = ?1
            WHERE name = ?2",
            (new_path, sound_name),
        ) {
            Err(DatabaseError::QueryError(e.to_string()))
        } else {
            Ok(())
        }
    }

    /// Updates the image_file in an existing row. The method verifies the new path is valid before performing
    /// the change.     
    pub fn update_sound_image_file(&mut self, sound_name: &str, new_path: &str) -> Result<(), DatabaseError> {
        if  let Err(e) = SoundDefinition::check_path (new_path, "image") {
            return Err(DatabaseError::FileError(e.to_string()));
        }
        if let Err(e) = self.conn.execute(
            "UPDATE sound_definitions
            SET image_file = ?1
            WHERE name = ?2",
            (new_path, sound_name),
        ) {
            Err(DatabaseError::QueryError(e.to_string()))
        } else {
            Ok(())
        }
    }    

    /// Creates a vector containing a copy of every SoundDefinition currently stored in the Database.
    pub fn list_sounds(&self) -> Result<Vec<SoundDefinition>> {
        let mut stmt = self.conn.prepare(
            "SELECT name, sort_order, sound_file, category, image_file FROM sound_definitions"
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(SoundDefinition::new(
                &row.get::<_, String>(0)?, 
                row.get::<_, i64>(1)?, 
                &row.get::<_, String>(2)?,
                &row.get::<_, String>(3)?,
                &row.get::<_, String>(4)?
            ).expect("A row could not be loaded from the database"))
        })?;
        rows.collect()
    }

    // Returns the number of items in the database
    pub fn get_row_number(&self) -> i64 {
        self.conn.last_insert_rowid()
    }

}


