<script>
  export let name = '';
  $: displayName = name;
</script>

<span>{displayName}</span>
