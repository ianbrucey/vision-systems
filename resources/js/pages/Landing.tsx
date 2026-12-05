import { useEffect, useState } from 'react';
import { Head } from '@inertiajs/react';

import Footer from '../components/landing/Footer';
import Hero from '../components/landing/Hero';
import Nav from '../components/landing/Nav';
import Packs from '../components/landing/Packs';
import Platform from '../components/landing/Platform';
import { type ThemeKey } from '../components/landing/ThemeSwitcher';
import Trust from '../components/landing/Trust';

/**
 * Phase 1 landing page (spec 001). Public Inertia page, Ocean Deep by
 * default, theme choice in React state only (013-O06). No "Sign in" link
 * until Phase 2 auth (decision D-01).
 */
export default function Landing() {
    const [theme, setTheme] = useState<ThemeKey>('ocean');

    useEffect(() => {
        document.documentElement.setAttribute('data-theme', theme);
    }, [theme]);

    return (
        <div className="landing">
            <Head title="Vision Systems — Every document. Every answer. Traceable to the page." />
            <Nav theme={theme} onThemeChange={setTheme} />
            <main id="top">
                <Hero />
                <Platform />
                <Packs />
                <Trust />
            </main>
            <Footer />
        </div>
    );
}
