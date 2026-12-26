export type Appearance = 'system' | 'light' | 'dark';
export type Tiles = 'regular' | 'compact';

// The script in `resources/views/app.html` applies the saved choices before the page renders...

export function currentAppearance(): Appearance {
    const theme = rootData().theme;

    return theme === 'light' || theme === 'dark' ? theme : 'system';
}

export function setAppearance(appearance: Appearance) {
    if (appearance === 'system') {
        delete rootData().theme;
    } else {
        rootData().theme = appearance;
    }

    save('appearance', appearance);
}

export function currentTiles(): Tiles {
    return rootData().tiles === 'compact' ? 'compact' : 'regular';
}

export function setTiles(tiles: Tiles) {
    rootData().tiles = tiles;

    save('tiles', tiles);
}

function rootData(): DOMStringMap {
    return typeof document === 'undefined' ? {} : document.documentElement.dataset;
}

function save(key: string, value: string) {
    try {
        localStorage.setItem(key, value);
    } catch {
        // Without storage, the choice lasts until the page is reloaded...
    }
}
