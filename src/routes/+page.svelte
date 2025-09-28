<script lang="ts">
  import { getGrid, search } from "$lib/utils/steam-grid-db.service";
  import { image } from "@tauri-apps/api";
  import { invoke } from "@tauri-apps/api/core";
  import { fetch } from "@tauri-apps/plugin-http";

  let lutris: any = $state({});
  let lutrisArts: any = $state({});

  let games = $state([]);

  async function get_games() {
    lutris = await invoke("find_pga_db");
    lutrisArts = await invoke("list_lutris_art_files");

    let games = lutris.games;
    games.forEach(async (game: any) => {
      game.banner = await get_image(
        lutrisArts.banners.find((banner: any) => banner.includes(game.slug))
      );
      game.cover = await get_image(
        lutrisArts.covers.find((cover: any) => cover.includes(game.slug))
      );
    });
  }

  async function get_image(url: string) {
    if (url == null) return null;
    return (
      "data:image/png;base64," +
      (await invoke("read_image_base64", { path: url }))
    );
  }

  async function syncGames() {
    lutris.games.forEach(async (game: any) => {
      let result = await search(game.name);
      console.log(game.name)
      console.log(result)
      if (result.length > 0) {
        let grid = await getGrid(result[0].id, game.name);
        game.cover = grid;
      }
    });
  }
  get_games();
</script>
  <button on:click={syncGames}>VAI PORRA</button>

<div class="flex flex-row flex-wrap w-full">
  
  {#each lutris.games as game}
    <div class="flex flex-col w-1/4">
      <img src={game.cover} alt="" width="120px" />
      <p>{game.name}</p>
    </div>
  {/each}
</div>
