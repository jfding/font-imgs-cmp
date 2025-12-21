// Character data from Rust (will be injected)
const allCharacters = __CHARACTERS_DATA__;
const font1 = "__FONT1__";
const font2 = "__FONT2__";

// Initialize threshold
let currentThreshold = __INITIAL_THRESHOLD__;

// Get DOM elements
const thresholdSlider = document.getElementById('threshold-slider');
const thresholdInput = document.getElementById('threshold-input');
const differentContainer = document.getElementById('different-characters');
const sameContainer = document.getElementById('same-characters');
const statTotal = document.getElementById('stat-total');
const statSame = document.getElementById('stat-same');
const statDifferent = document.getElementById('stat-different');
const sameCount = document.getElementById('same-count');
const differentCount = document.getElementById('different-count');

// Sync slider and input
thresholdSlider.addEventListener('input', (e) => {
    thresholdInput.value = e.target.value;
    currentThreshold = parseInt(e.target.value);
    filterCharacters();
});

thresholdInput.addEventListener('input', (e) => {
    let value = parseInt(e.target.value);
    if (isNaN(value) || value < 0) value = 0;
    if (value > 100) value = 100;
    thresholdSlider.value = value;
    thresholdInput.value = value;
    currentThreshold = value;
    filterCharacters();
});

// Filter and display characters
function filterCharacters() {
    const same = [];
    const different = [];

    allCharacters.forEach(char => {
        const distance = char.distance !== null && char.distance !== undefined ? char.distance : Infinity;
        if (distance <= currentThreshold) {
            same.push(char);
        } else {
            different.push(char);
        }
    });

    // Update stats
    statTotal.textContent = allCharacters.length;
    statSame.textContent = same.length;
    statDifferent.textContent = different.length;
    sameCount.textContent = same.length;
    differentCount.textContent = different.length;

    // Render characters
    renderCharacters(sameContainer, same, 'same');
    renderCharacters(differentContainer, different, 'different');
}

// Render character cards
function renderCharacters(container, characters, type) {
    if (characters.length === 0) {
        container.innerHTML = '<div class="empty-message">No characters in this category.</div>';
        return;
    }

    container.innerHTML = characters.map(char => {
        const unicodeHex = char.code_point.replace('U+', '');
        const img1Path = `images/${unicodeHex}-${font1}.jpg`;
        const img2Path = `images/${unicodeHex}-${font2}.jpg`;
        const distanceHtml = char.distance !== null && char.distance !== undefined 
            ? `<div class="character-distance">Distance: ${char.distance}</div>` 
            : '';

        return `
            <div class="character-card">
                <div class="character-info">
                    <div class="character-char">${escapeHtml(char.char)}</div>
                    <div class="character-code">${char.code_point}</div>
                    ${distanceHtml}
                </div>
                <div class="images-container">
                    <div class="image-wrapper">
                        <img src="${img1Path}" alt="${escapeHtml(char.char)} - ${font1}" 
                             onerror="this.style.display='none'; this.nextElementSibling.style.display='block';">
                        <div class="image-label" style="display:none;">Image not available</div>
                        <div class="image-label">${font1}</div>
                    </div>
                    <div class="image-wrapper">
                        <img src="${img2Path}" alt="${escapeHtml(char.char)} - ${font2}" 
                             onerror="this.style.display='none'; this.nextElementSibling.style.display='block';">
                        <div class="image-label" style="display:none;">Image not available</div>
                        <div class="image-label">${font2}</div>
                    </div>
                </div>
            </div>
        `;
    }).join('');
}

// HTML escape function
function escapeHtml(text) {
    const div = document.createElement('div');
    div.textContent = text;
    return div.innerHTML;
}

// Initialize
filterCharacters();
