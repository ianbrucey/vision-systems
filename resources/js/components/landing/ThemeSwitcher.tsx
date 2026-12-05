export type ThemeKey = 'ocean' | 'calm-ocean' | 'grove';

type ThemeSwitcherProps = {
    theme: ThemeKey;
    onThemeChange: (theme: ThemeKey) => void;
};

const THEMES: { key: ThemeKey; label: string; swatchClass: string }[] = [
    { key: 'ocean', label: 'Ocean Deep theme', swatchClass: 'sw-ocean' },
    { key: 'calm-ocean', label: 'Calm Deep Ocean theme', swatchClass: 'sw-calm-ocean' },
    { key: 'grove', label: 'Earth Grove theme', swatchClass: 'sw-grove' },
];

/**
 * Theme switcher. Daylight is defined in the token table but held out of
 * the shipped switcher per 013-O02 (light themes ship only when Ian
 * decides). Theme choice lives in React state only, per 013-O06.
 */
export default function ThemeSwitcher({ theme, onThemeChange }: ThemeSwitcherProps) {
    return (
        <div className="theme-switch" role="group" aria-label="Theme">
            {THEMES.map(({ key, label, swatchClass }) => (
                <button
                    key={key}
                    type="button"
                    aria-pressed={theme === key}
                    title={label}
                    aria-label={label}
                    onClick={() => onThemeChange(key)}
                >
                    <span className={`sw ${swatchClass}`} />
                </button>
            ))}
        </div>
    );
}
