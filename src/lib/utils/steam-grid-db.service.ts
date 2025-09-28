import { fetch } from "@tauri-apps/plugin-http";

const baseUrl = 'https://www.steamgriddb.com/api/v2/';
const token = 'f66d29915ba18e571f169e9dc6bd04c4'
export async function search(name: string) {
    const response = await fetch(`${baseUrl}search/autocomplete/${encodeURIComponent(name)}`, {
        method: 'GET',
        headers: {
            'Authorization': `Bearer ${token}`,
            'Content-Type': 'application/json'
        }
    });
    //get data
    return (await response.json()).data
}
export async function getGrid(id: number, name: string) {
    const response = await fetch(`${baseUrl}grids/game/${id}`, {
        method: 'GET',
        headers: {
            'Authorization': `Bearer ${token}`,
            'Content-Type': 'application/json'
        }
    });
    const results = (await response.json()).data as { url: string }[];
    console.log(name, results)
    if (!results?.length) return null;

    const imgResp = await fetch(results[0].url);
    const blob = await imgResp.blob();
    return URL.createObjectURL(blob); // <<< retorna "blob:..."
   
}
function blobToDataURL(blob: Blob): Promise<string> {
    return new Promise((resolve, reject) => {
        const r = new FileReader();
        r.onloadend = () => resolve(r.result as string); // "data:image/...;base64,XXXX"
        r.onerror = reject;
        r.readAsDataURL(blob);
    });
}