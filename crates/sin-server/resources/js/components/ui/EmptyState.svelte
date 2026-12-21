<script lang="ts">
  interface Props {
    title: string;
    description?: string;
    actionLabel?: string;
    onAction?: () => void;
    compact?: boolean;
  }

  let {
    title,
    description,
    actionLabel,
    onAction,
    compact = false,
  }: Props = $props();
</script>

<div class="sin-empty" class:is-compact={compact} role="status">
  <strong class="sin-empty-title">{title}</strong>
  {#if description}
    <p class="sin-empty-desc">{description}</p>
  {/if}
  {#if actionLabel && onAction}
    <button type="button" class="btn btn-quiet btn-compact" onclick={onAction}>
      {actionLabel}
    </button>
  {/if}
</div>

<style>
  .sin-empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.45rem;
    text-align: center;
    padding: 1.5rem 1.1rem;
    background: var(--bg-sheet);
    border: 1px dashed var(--border-control);
    border-radius: var(--radius-md);
    color: var(--ink-secondary);
  }
  .sin-empty.is-compact {
    padding: 1rem 0.9rem;
    border-style: solid;
    border-color: var(--border-rule);
    background: transparent;
  }
  .sin-empty-title {
    color: var(--ink-primary);
    font-size: 0.94rem;
    overflow-wrap: anywhere;
  }
  .sin-empty-desc {
    margin: 0;
    font-size: 0.84rem;
    max-width: 52ch;
    overflow-wrap: anywhere;
  }
</style>
