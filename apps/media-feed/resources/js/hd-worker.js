// Downloads a photo off the main thread, and hands it back as a file.
onmessage = async ({ data: url }) => {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`The photo answered ${response.status}`);
  postMessage(await response.blob());
};
