// Main JavaScript entry point for Ancestral Tree Engine

let engine = null;
let animationId = null;
let lastFrameTime = 0;
let frameCount = 0;
let fpsUpdateTime = 0;

// Initialize the application
async function init() {
    try {
        // Import the WASM module
        const wasm = await import('../pkg/ancestral_tree.js');
        await wasm.default();

        // Set up canvas
        const canvas = document.getElementById('canvas');
        resizeCanvas(canvas);

        // Create the engine
        engine = new wasm.AncestralTreeEngine('canvas');

        // Set up event listeners
        setupEventListeners(canvas);
        setupControls();

        // Hide loading screen
        document.getElementById('loading').classList.add('hidden');

        // Update initial UI
        updateInfo();

        // Start the render loop
        requestAnimationFrame(render);

        console.log('Ancestral Tree Engine initialized successfully!');
    } catch (error) {
        console.error('Failed to initialize:', error);
        document.getElementById('loading').innerHTML = `
            <p style="color: #ff6b6b;">Failed to initialize: ${error.message}</p>
            <p style="color: rgba(255,255,255,0.5); margin-top: 10px; font-size: 0.8rem;">
                Make sure you've built the WASM module with: wasm-pack build --target web
            </p>
        `;
    }
}

// Resize canvas to match window
function resizeCanvas(canvas) {
    const dpr = window.devicePixelRatio || 1;
    const width = window.innerWidth;
    const height = window.innerHeight;

    canvas.width = width * dpr;
    canvas.height = height * dpr;
    canvas.style.width = width + 'px';
    canvas.style.height = height + 'px';

    if (engine) {
        engine.resize(canvas.width, canvas.height);
    }
}

// Main render loop
function render(timestamp) {
    if (!engine) return;

    // Update engine
    engine.update(timestamp);

    // Calculate FPS
    frameCount++;
    if (timestamp - fpsUpdateTime >= 1000) {
        const fps = Math.round(frameCount * 1000 / (timestamp - fpsUpdateTime));
        document.getElementById('fps').textContent = fps;
        frameCount = 0;
        fpsUpdateTime = timestamp;
    }

    // Update info display
    if (Math.floor(timestamp / 100) !== Math.floor(lastFrameTime / 100)) {
        updateInfo();
    }
    lastFrameTime = timestamp;

    // Continue loop
    animationId = requestAnimationFrame(render);
}

// Update info panel
function updateInfo() {
    if (!engine) return;

    document.getElementById('node-count').textContent = engine.get_node_count();
    document.getElementById('growth-progress').textContent =
        Math.round(engine.get_growth_progress() * 100) + '%';
}

// Set up mouse/touch event listeners
function setupEventListeners(canvas) {
    let isShiftHeld = false;

    // Mouse events
    canvas.addEventListener('mousedown', (e) => {
        engine.on_mouse_down(e.clientX, e.clientY);
    });

    canvas.addEventListener('mouseup', () => {
        engine.on_mouse_up();
    });

    canvas.addEventListener('mouseleave', () => {
        engine.on_mouse_up();
    });

    canvas.addEventListener('mousemove', (e) => {
        engine.on_mouse_move(e.clientX, e.clientY, isShiftHeld);
    });

    canvas.addEventListener('wheel', (e) => {
        e.preventDefault();
        engine.on_wheel(e.deltaY * 0.01);
    }, { passive: false });

    // Keyboard events
    window.addEventListener('keydown', (e) => {
        if (e.key === 'Shift') isShiftHeld = true;
    });

    window.addEventListener('keyup', (e) => {
        if (e.key === 'Shift') isShiftHeld = false;
    });

    // Touch events for mobile
    let touchStartX = 0;
    let touchStartY = 0;

    canvas.addEventListener('touchstart', (e) => {
        if (e.touches.length === 1) {
            touchStartX = e.touches[0].clientX;
            touchStartY = e.touches[0].clientY;
            engine.on_mouse_down(touchStartX, touchStartY);
        }
    });

    canvas.addEventListener('touchmove', (e) => {
        e.preventDefault();
        if (e.touches.length === 1) {
            engine.on_mouse_move(e.touches[0].clientX, e.touches[0].clientY, false);
        } else if (e.touches.length === 2) {
            // Pinch to zoom
            const dist = Math.hypot(
                e.touches[0].clientX - e.touches[1].clientX,
                e.touches[0].clientY - e.touches[1].clientY
            );
            // This is simplified; would need previous distance for proper pinch
        }
    }, { passive: false });

    canvas.addEventListener('touchend', () => {
        engine.on_mouse_up();
    });

    // Resize handler
    window.addEventListener('resize', () => {
        resizeCanvas(canvas);
    });
}

// Set up UI control listeners
function setupControls() {
    // Tree depth
    setupSlider('depth', (value) => {
        engine.set_max_depth(parseInt(value));
    }, (value) => value);

    // Branch angle
    setupSlider('branch-angle', (value) => {
        engine.set_branch_angle(parseFloat(value));
    }, (value) => value + '°');

    // Length decay
    setupSlider('length-decay', (value) => {
        engine.set_length_decay(value / 100);
    }, (value) => (value / 100).toFixed(2));

    // Thickness decay
    setupSlider('thickness-decay', (value) => {
        engine.set_thickness_decay(value / 100);
    }, (value) => (value / 100).toFixed(2));

    // Growth speed
    setupSlider('growth-speed', (value) => {
        engine.set_growth_speed(value / 100);
    }, (value) => (value / 100).toFixed(2));

    // Glow intensity
    setupSlider('glow-intensity', (value) => {
        engine.set_glow_intensity(value / 100);
    }, (value) => (value / 100).toFixed(1));

    // Firefly count
    setupSlider('firefly-count', (value) => {
        engine.set_firefly_count(parseInt(value));
    }, (value) => value);

    // Rotation speed
    setupSlider('rotate-speed', (value) => {
        engine.set_auto_rotate_speed(value / 100);
    }, (value) => (value / 100).toFixed(2));

    // Glow color
    document.getElementById('glow-color').addEventListener('input', (e) => {
        const color = hexToRgb(e.target.value);
        engine.set_glow_color(color.r, color.g, color.b);
    });

    // Firefly color
    document.getElementById('firefly-color').addEventListener('input', (e) => {
        const color = hexToRgb(e.target.value);
        engine.set_firefly_color(color.r, color.g, color.b);
    });

    // Auto-rotate checkbox
    document.getElementById('auto-rotate').addEventListener('change', (e) => {
        engine.set_auto_rotate(e.target.checked);
    });

    // Reset button
    document.getElementById('reset-btn').addEventListener('click', () => {
        engine.reset_growth();
    });

    // Preset buttons
    document.getElementById('preset-ethereal').addEventListener('click', () => {
        engine.preset_ethereal();
        updateSliderValues();
    });

    document.getElementById('preset-elegant').addEventListener('click', () => {
        engine.preset_elegant();
        updateSliderValues();
    });

    document.getElementById('preset-dense').addEventListener('click', () => {
        engine.preset_dense();
        updateSliderValues();
    });
}

// Helper to set up a slider with callback
function setupSlider(id, callback, formatValue) {
    const slider = document.getElementById(id);
    const valueDisplay = document.getElementById(id + '-value');

    slider.addEventListener('input', (e) => {
        const value = e.target.value;
        valueDisplay.textContent = formatValue(value);
        callback(value);
    });

    // Initial display update
    valueDisplay.textContent = formatValue(slider.value);
}

// Update slider values after preset change
function updateSliderValues() {
    // This would need to read back values from the engine
    // For now, we'll just reset growth
    setTimeout(() => updateInfo(), 100);
}

// Convert hex color to RGB
function hexToRgb(hex) {
    const result = /^#?([a-f\d]{2})([a-f\d]{2})([a-f\d]{2})$/i.exec(hex);
    return result ? {
        r: parseInt(result[1], 16),
        g: parseInt(result[2], 16),
        b: parseInt(result[3], 16)
    } : { r: 255, g: 255, b: 255 };
}

// Start the application
init();
