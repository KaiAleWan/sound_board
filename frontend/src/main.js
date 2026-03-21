const { invoke } = window.__TAURI__.core;

// Get the path to the resources (where bundled assets are stored)
let dbFileDir;
let soundFileDir;
let imageFileDir;
async function initPaths() {
  dbFileDir = await invoke('get_db_path');
  soundFileDir = await invoke('get_sounds_path');
  imageFileDir = await invoke('get_images_path');
}

// Load the full or filtered list of sounds in the database
async function loadSounds(category = 'none') {
  let sounds;
  if (category === 'none') {
      sounds = await invoke('list_database_contents', {databaseLocation: dbFileDir, soundFileLocation: soundFileDir});
  } else {
      sounds = await invoke('list_database_contents_by_category', {databaseLocation: dbFileDir, soundFileLocation: soundFileDir, category });
  }  
  renderSoundTiles(sounds);
}

// Handle category filter changes
document.getElementById('category-filter').addEventListener('change', async (e) => {
    const selectedCategory = e.target.value;
    if (selectedCategory === 'none') {
        await loadSounds(); // Load all sounds
    } else {
        await loadSounds(selectedCategory); // Load sounds for the selected category
    }
});

// Fetch categories and populate the dropdown
async function loadCategories() {
    const categories = await invoke('get_sound_categories', {databaseLocation: dbFileDir});
    const filterDropdown = document.getElementById('category-filter');

    // Clear existing options (except "All Categories")
    while (filterDropdown.options.length > 1) {
        filterDropdown.remove(1);
    }

    // Add each category to the dropdown
    categories.forEach(category => {
        const option = document.createElement('option');
        option.value = category;
        option.textContent = category;
        filterDropdown.appendChild(option);
    });
}

async function getImageDataUrl(imagePath) {
  try {
    // Use the FS plugin to read the image file
    const imageData = await invoke('plugin:fs|read_file', {path: imagePath} );
    // Convert the binary data to a data URL
    const blob = new Blob([imageData], { type: 'image/png' }); // Adjust MIME type as needed
    const dataUrl = URL.createObjectURL(blob);
    return dataUrl;
  } catch (error) {
    console.error('Error loading image:', error);
    return null;
  }
}


// Create one tile for each sound in the database
async function renderSoundTiles(sounds) {
  const grid = document.getElementById('soundboard-grid');
  grid.innerHTML = ''; // Clear existing tiles
  await Promise.all(sounds.map(async sound => {
    const soundFilePath = soundFileDir + "/" + sound.sound_file;
    // Path to the default sound icon
    let imageFilePath = imageFileDir + "/sound.jpg";
    if (sound.image_file != "") {
      imageFilePath = imageFileDir + "/" + sound.image_file;
    }
    const imageDataUrl = await getImageDataUrl(imageFilePath);
    const tile = document.createElement('div');
    tile.className = 'sound-tile';
    tile.draggable = true;
    tile.innerHTML = `
      ${imageDataUrl ? `<img src="${imageDataUrl}" alt="${sound.name}">` : '<div class="placeholder"></div>'}
      <div class="category">${sound.category}</div>
      <div class="name">${sound.name}</div>
      <div class="actions">
        <button class="play-btn" data-sound="${soundFilePath}">▶</button>
        <button class="edit-btn" data-id="${sound.name}">✏</button>
      </div>
    `;
    grid.appendChild(tile);
  }));

  // Add event listeners after rendering
  addTileEventListeners();
}

// Add functionality to the 'play' buttons
function addTileEventListeners() {
  document.querySelectorAll('.play-btn').forEach(btn => {
    btn.addEventListener('click', async (e) => {
      const soundPath = e.target.getAttribute('data-sound');
      // Use the FS plugin to read the sound file
      const soundData = await invoke('plugin:fs|read_file', {path: soundPath} );
      // Convert the ArrayBuffer to a Blob
      const blob = new Blob([soundData], { type: 'audio/mp3' });
      // Create a data URL from the Blob
      const dataUrl = URL.createObjectURL(blob);
      // Use the data URL to play the sound
      playSound(dataUrl);
    });
  });

  // Add functionality to the 'edit' buttons
  document.querySelectorAll('.edit-btn').forEach(btn => {
    btn.addEventListener('click', async (e) => {
      const soundName = e.target.getAttribute('data-id');
      editSound(soundName);
    });
  });
}

// Play a sound
async function playSound(path) {
  const audio = new Audio(path);
  audio.play().catch(e => console.error("Playback failed:", e));
}

// Global variable to store the currently edited sound
let currentSound = null;

// Open the edit modal
async function editSound(name) {
  try {
    const sound = await invoke("get_sound", {databaseLocation: dbFileDir, name});
    currentSound = sound[0];
    const modal = document.getElementById('editSoundModal');
    document.getElementById('soundCategory').value = currentSound.category;
    document.getElementById('soundName').value = currentSound.name;

    // Populate image options
    const imageOptionsContainer = document.querySelector('.image-options');
    imageOptionsContainer.innerHTML = '';       

    // Add icon selection based on the existing images
    try {
      const imageList = await invoke("get_image_files", {imageFileLocation: imageFileDir});
      let images = [];
      imageList.forEach(image => {
        images.push({name: image, path: imageFileDir + "/" + image});
      });
      await Promise.all(images.map(async image => {
        const imageDataUrl = await getImageDataUrl(image.path);
        const option = document.createElement('div');
        option.className = 'image-option';
        option.innerHTML = `
          <input type="radio" name="soundImage" id="${image.name}" value="${image.path}"
                ${sound.imagePath === image.path ? 'checked' : ''}>
          <label for="${image.name}">
            <img src="${imageDataUrl}" alt="${image.name}" class="${sound.imagePath === image.path ? 'selected' : ''}">
          </label>
        `;
        imageOptionsContainer.appendChild(option);
      }));
    } catch (imageFileError) {
      console.error(imageFileError);
    }    

    // Show the modal
    modal.style.display = 'block';

    // Handle radio button changes
    document.querySelectorAll('.image-option input').forEach(input => {
      input.addEventListener('change', (e) => {
        document.querySelectorAll('.image-option img').forEach(img => {
          img.classList.remove('selected');
        });
        const selectedImg = e.target.nextElementSibling.querySelector('img');
        selectedImg.classList.add('selected');
      });
    }); 

  } catch(soundError) {
    console.error(soundError);
  }
}

// Close the modal
document.querySelector('.close').addEventListener('click', () => {
  document.getElementById('editSoundModal').style.display = 'none';
});

document.querySelector('.cancel-btn').addEventListener('click', () => {
  document.getElementById('editSoundModal').style.display = 'none';
});

// Handle form submission
document.getElementById('editSoundForm').addEventListener('submit', async (e) => {
  e.preventDefault();
  const newName = document.getElementById('soundName').value;
  const newCategory = document.getElementById('soundCategory').value;
  const selectedImage = document.querySelector('input[name="soundImage"]:checked')?.value.split("/").pop();

  // Update the Sound fields in the database
  try { 
    if (currentSound.category != newCategory) {
      // Update the name of the category used for the sound in the database
      await invoke('update_existing_sound_category', {
        databaseLocation: dbFileDir,
        soundName: currentSound.name,
        newCategory: newCategory
      });      
      loadCategories();
    }
    if (currentSound.image != selectedImage) {
      // Update the name of the image in the database
      await invoke('update_existing_sound_image', {
        databaseLocation: dbFileDir,
        soundName: currentSound.name,
        newImageFile: selectedImage
      });      
    }     
    // Update the name and the image of the sound in the database
    if (currentSound.name != newName) {
      // Update the name of the sound in the database
      await invoke('update_existing_sound_name', {
        databaseLocation: dbFileDir,
        soundName: currentSound.name,
        newName: newName
      });      
    }            

    // Refresh the sound list
    await loadSounds();
    document.getElementById('editSoundModal').style.display = 'none';
  } catch (error) {
    console.error("Failed to update sound:", error);
  }
});

// Close the modal when clicking outside
window.addEventListener('click', (e) => {
  const modal = document.getElementById('editSoundModal');
  if (e.target === modal) {
    modal.style.display = 'none';
  }
});

// Load sounds and categories when the page loads
window.addEventListener('DOMContentLoaded', async () => {
    await initPaths(); // Load path variables
    await loadCategories(); // Load all available categories into the filter
    await loadSounds(); // Load all sounds by default
});