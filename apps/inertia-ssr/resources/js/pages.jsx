const pages = import.meta.glob('./pages/*.jsx', { eager: true });

export const resolve = (name) => pages[`./pages/${name}.jsx`];
export const title = (title) => `${title} - Recipes`;
