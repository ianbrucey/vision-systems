import Button from '../ui/Button';
import ThemeSwitcher, { type ThemeKey } from './ThemeSwitcher';

type NavProps = {
    theme: ThemeKey;
    onThemeChange: (theme: ThemeKey) => void;
};

/**
 * Public nav. No "Sign in" link yet: auth lands in Phase 2, so the link
 * would 404 (spec 001, decision D-01). It returns with Phase 2.
 */
export default function Nav({ theme, onThemeChange }: NavProps) {
    return (
        <header className="nav">
            <div className="wrap nav-in">
                <a className="brand" href="#top">
                    <span className="brand-mark" aria-hidden="true" />
                    Vision Systems
                </a>
                <nav className="nav-links" aria-label="Sections">
                    <a className="nav-section" href="#platform">
                        Platform
                    </a>
                    <a className="nav-section" href="#packs">
                        Packs
                    </a>
                    <a className="nav-section" href="#trust">
                        Trust
                    </a>
                </nav>
                <ThemeSwitcher theme={theme} onThemeChange={onThemeChange} />
                <Button href="#cta">Request access</Button>
            </div>
        </header>
    );
}
