import { Head, Link } from '@inertiajs/react';
import { useState } from 'react';

export default function Recipes({ recipes }) {
    const [liked, setLiked] = useState(0);
    const [query, setQuery] = useState('');

    return (
        <>
            <Head title="All recipes"><meta name="description" content={`${recipes.length} recipes`} /></Head>
            <h1>Recipes</h1>
            <label>Filter <input name="filter" value={query} onChange={(event) => setQuery(event.target.value)} /></label>
            <ul id="recipes">
                {recipes.filter((recipe) => recipe.toLowerCase().includes(query.toLowerCase())).map((recipe) => <li key={recipe}>{recipe}</li>)}
            </ul>
            <button onClick={() => setLiked(liked + 1)}>Like</button> <output>{liked} likes</output>
            <nav><Link href="/kitchen">Kitchen</Link> <Link href="/clock">Clock</Link> <Link href="/account">Account</Link></nav>
        </>
    );
}
