<script>
  let { children } = $props();
  import "../app.css";
</script>

<main class=" bg-slate-800 w-screen h-screen pt-14 overflow-y-auto">
  {@render children()}
</main>

<style lang="postcss">
  @reference "tailwindcss";
</style>
