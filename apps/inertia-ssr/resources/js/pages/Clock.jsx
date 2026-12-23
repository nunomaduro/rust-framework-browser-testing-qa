import { Head } from '@inertiajs/react';
import { useState } from 'react';

// Renders one thing on the server and another in the browser, a common mistake...
export default function Clock() {
    const [clicks, setClicks] = useState(0);

    return (
        <>
            <Head title="Clock" />
            <p id="zone">Rendered {typeof window === 'undefined' ? 'on the server' : 'in the browser'}</p>
            <button onClick={() => setClicks(clicks + 1)}>Wind</button> <output>{clicks} turns</output>
        </>
    );
}
