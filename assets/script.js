// Character data from Rust (will be injected)
const allCharacters = __CHARACTERS_DATA__;
const font1 = "__FONT1__";
const font2 = "__FONT2__";

// Initialize threshold
let currentThreshold = __INITIAL_THRESHOLD__;

// Pagination settings
const ITEMS_PER_PAGE = 50; // Render 50 items at a time
const RENDER_BATCH_SIZE = 10; // Render 10 items per animation frame

// State
let filteredSame = [];
let filteredDifferent = [];
let currentSamePage = 0;
let currentDifferentPage = 0;
let searchQuery = '';
let renderTimeout = null;
let isRendering = false;

// Get DOM elements
const thresholdSlider = document.getElementById('threshold-slider');
const thresholdInput = document.getElementById('threshold-input');
const searchInput = document.getElementById('search-input');
const differentContainer = document.getElementById('different-characters');
const sameContainer = document.getElementById('same-characters');
const statTotal = document.getElementById('stat-total');
const statSame = document.getElementById('stat-same');
const statDifferent = document.getElementById('stat-different');
const sameCount = document.getElementById('same-count');
const differentCount = document.getElementById('different-count');

// Search input handler
if (searchInput) {
    searchInput.addEventListener('input', (e) => {
        searchQuery = e.target.value.trim();
        debouncedFilterCharacters();
    });
}

// Debounce function
function debounce(func, wait) {
    return function executedFunction(...args) {
        const later = () => {
            clearTimeout(renderTimeout);
            func(...args);
        };
        clearTimeout(renderTimeout);
        renderTimeout = setTimeout(later, wait);
    };
}

// Sync slider and input with debouncing
thresholdSlider.addEventListener('input', (e) => {
    thresholdInput.value = e.target.value;
    currentThreshold = parseInt(e.target.value);
    debouncedFilterCharacters();
});

thresholdInput.addEventListener('input', (e) => {
    let value = parseInt(e.target.value);
    if (isNaN(value) || value < 0) value = 0;
    if (value > 10000) value = 10000;
    thresholdSlider.value = value;
    thresholdInput.value = value;
    currentThreshold = value;
    debouncedFilterCharacters();
});

// Debounced filter function
const debouncedFilterCharacters = debounce(filterCharacters, 150);

// Filter characters (without rendering)
function filterCharacters() {
    if (isRendering) return;
    
    filteredSame = [];
    filteredDifferent = [];

    allCharacters.forEach(char => {
        // Apply search filter
        const matchesSearch = !searchQuery || 
            char.char.includes(searchQuery) || 
            char.code_point.toLowerCase().includes(searchQuery.toLowerCase());
        
        if (!matchesSearch) return;

        const distance = char.distance !== null && char.distance !== undefined ? char.distance : Infinity;
        if (distance <= currentThreshold) {
            filteredSame.push(char);
        } else {
            filteredDifferent.push(char);
        }
    });

    // Reset pagination
    currentSamePage = 0;
    currentDifferentPage = 0;

    // Update stats
    statTotal.textContent = allCharacters.length;
    statSame.textContent = filteredSame.length;
    statDifferent.textContent = filteredDifferent.length;
    sameCount.textContent = filteredSame.length;
    differentCount.textContent = filteredDifferent.length;

    // Render characters with pagination
    renderCharactersPaginated();
}

// Render characters with pagination and lazy loading
function renderCharactersPaginated() {
    if (isRendering) return;
    isRendering = true;

    // Clear containers
    sameContainer.innerHTML = '';
    differentContainer.innerHTML = '';

    // Calculate pagination
    const sameStart = currentSamePage * ITEMS_PER_PAGE;
    const sameEnd = Math.min(sameStart + ITEMS_PER_PAGE, filteredSame.length);
    const samePage = filteredSame.slice(sameStart, sameEnd);

    const differentStart = currentDifferentPage * ITEMS_PER_PAGE;
    const differentEnd = Math.min(differentStart + ITEMS_PER_PAGE, filteredDifferent.length);
    const differentPage = filteredDifferent.slice(differentStart, differentEnd);

    // Render incrementally
    renderIncremental(sameContainer, samePage, 'same', sameStart, filteredSame.length);
    renderIncremental(differentContainer, differentPage, 'different', differentStart, filteredDifferent.length);

    isRendering = false;
}

// Incremental rendering using requestAnimationFrame
function renderIncremental(container, characters, type, startIndex, total) {
    if (characters.length === 0) {
        container.innerHTML = '<div class="empty-message">No characters in this category.</div>';
        return;
    }

    let index = 0;
    const fragment = document.createDocumentFragment();

    function renderBatch() {
        const endIndex = Math.min(index + RENDER_BATCH_SIZE, characters.length);
        
        for (let i = index; i < endIndex; i++) {
            const char = characters[i];
            const card = createCharacterCard(char, type);
            fragment.appendChild(card);
        }

        index = endIndex;

        if (index < characters.length) {
            requestAnimationFrame(renderBatch);
        } else {
            container.appendChild(fragment);
            addPaginationControls(container, type, startIndex, total);
        }
    }

    requestAnimationFrame(renderBatch);
}

// Create a single character card element
function createCharacterCard(char, type) {
    const unicodeHex = char.code_point.replace('U+', '');
    const img1Path = `images/${unicodeHex}-${font1}.jpg`;
    const img2Path = `images/${unicodeHex}-${font2}.jpg`;
    const distanceHtml = char.distance !== null && char.distance !== undefined 
        ? `<div class="character-distance">Distance: ${char.distance}</div>` 
        : '';

    const card = document.createElement('div');
    card.className = 'character-card';
    card.innerHTML = `
        <div class="character-info">
            <div class="character-char">${escapeHtml(char.char)}</div>
            <div class="character-code">${char.code_point}</div>
            ${distanceHtml}
        </div>
        <div class="images-container">
            <div class="image-wrapper">
                <img data-src="${img1Path}" alt="${escapeHtml(char.char)} - ${font1}" 
                     onerror="this.style.display='none'; this.nextElementSibling.style.display='block';">
                <div class="image-label" style="display:none;">Image not available</div>
                <div class="image-label">${font1}</div>
            </div>
            <div class="image-wrapper">
                <img data-src="${img2Path}" alt="${escapeHtml(char.char)} - ${font2}" 
                     onerror="this.style.display='none'; this.nextElementSibling.style.display='block';">
                <div class="image-label" style="display:none;">Image not available</div>
                <div class="image-label">${font2}</div>
            </div>
        </div>
    `;

    // Lazy load images - use native lazy loading (widely supported)
    const images = card.querySelectorAll('img[data-src]');
    images.forEach(img => {
        img.loading = 'lazy';
        img.src = img.dataset.src;
        img.removeAttribute('data-src');
    });

    return card;
}

// Add pagination controls
function addPaginationControls(container, type, startIndex, total) {
    // Remove existing pagination if any
    const existingPagination = container.querySelector('.pagination');
    if (existingPagination) {
        existingPagination.remove();
    }

    if (total <= ITEMS_PER_PAGE) return;

    const currentPage = type === 'same' ? currentSamePage : currentDifferentPage;
    const totalPages = Math.ceil(total / ITEMS_PER_PAGE);
    const showing = `${startIndex + 1}-${Math.min(startIndex + ITEMS_PER_PAGE, total)} of ${total}`;

    const pagination = document.createElement('div');
    pagination.className = 'pagination';
    pagination.innerHTML = `
        <div class="pagination-info">Showing ${showing}</div>
        <div class="pagination-controls">
            <button class="pagination-btn" ${currentPage === 0 ? 'disabled' : ''} 
                    onclick="changePage('${type}', ${currentPage - 1})">Previous</button>
            <span class="pagination-page">Page ${currentPage + 1} of ${totalPages}</span>
            <button class="pagination-btn" ${currentPage >= totalPages - 1 ? 'disabled' : ''} 
                    onclick="changePage('${type}', ${currentPage + 1})">Next</button>
        </div>
    `;
    container.appendChild(pagination);
}

// Change page function (needs to be global for onclick)
window.changePage = function(type, page) {
    if (type === 'same') {
        currentSamePage = Math.max(0, Math.min(page, Math.ceil(filteredSame.length / ITEMS_PER_PAGE) - 1));
    } else {
        currentDifferentPage = Math.max(0, Math.min(page, Math.ceil(filteredDifferent.length / ITEMS_PER_PAGE) - 1));
    }
    renderCharactersPaginated();
    // Scroll to top of section
    const container = type === 'same' ? sameContainer : differentContainer;
    container.scrollIntoView({ behavior: 'smooth', block: 'start' });
};

// HTML escape function
function escapeHtml(text) {
    const div = document.createElement('div');
    div.textContent = text;
    return div.innerHTML;
}

// Initialize
filterCharacters();
