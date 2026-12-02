<script lang="ts">
  import { Button } from '$lib/components/ui/button'
  import { Input } from '$lib/components/ui/input'
  import { Badge } from '$lib/components/ui/badge'
  import { Label } from '$lib/components/ui/label'
  import { ScrollArea } from '$lib/components/ui/scroll-area'
  import * as Card from '$lib/components/ui/card'
  import * as Tabs from '$lib/components/ui/tabs'
  import * as Table from '$lib/components/ui/table'
  import * as Select from '$lib/components/ui/select'
  import * as AlertDialog from '$lib/components/ui/alert-dialog'
  import {
    BookOpen,
    CircleX,
    Cpu,
    FileCode,
    LoaderCircle,
    Play,
    ScanLine,
    Square,
    Terminal,
    TriangleAlert,
  } from '@lucide/svelte'
  import Editor from './features/editor/Editor.svelte'
  import AstGraph from './features/ast/AstGraph.svelte'
  import BytecodeView from './features/bytecode/BytecodeView.svelte'
  import NativeView from './features/bytecode/NativeView.svelte'
  import SemanticStack from './features/semantic-stack/SemanticStack.svelte'
  import { examples } from './features/examples/catalog'
  import {
    analyzeSource,
    cancelRun,
    inspectNative,
    runSource,
    commandErrorMessage,
  } from '$lib/ipc/compiler'
  import strings from './locales/es.json'
  import type {
    AnalysisDto,
    BytecodeDto,
    DiagnosticDto,
    LocationDto,
    NativeInspectionDto,
    SymbolDto,
    TokenDto,
  } from '$lib/types/compiler'

  type Status = 'ready' | 'analyzing' | 'running' | 'cancelled' | 'failed'
  let source = $state(examples[0]!.source)
  let loadedSource = $state(examples[0]!.source)
  let exampleId = $state(examples[0]!.id)
  let loadedExampleId = $state(examples[0]!.id)
  let selectedExample = $derived(
    examples.find((example) => example.id === exampleId)!,
  )
  let loadedExample = $derived(
    examples.find((example) => example.id === loadedExampleId)!,
  )
  let replaceOpen = $state(false)
  const runShortcut = navigator.platform.startsWith('Mac') ? '⌘↵' : 'Ctrl ↵'
  let bytecode = $state<BytecodeDto>({ rows: [], truncated: false })
  let nativeInspection = $state<NativeInspectionDto | null>(null)
  let nativeInspectionRevision = $state<number | null>(null)
  let nativeBusy = $state(false)
  let virtualPath = $state('main.itd')
  let status = $state<Status>('ready')
  let diagnostics = $state<DiagnosticDto[]>([])
  let tokens = $state<TokenDto[]>([])
  let symbols = $state<SymbolDto[]>([])
  let ast = $state<AnalysisDto['ast']>({ nodes: [], truncated: false })
  let semanticAst = $state<AnalysisDto['semanticAst']>(null)
  let semanticStack = $state<AnalysisDto['semanticStack']>(null)
  let treeView = $state('syntax')
  const emptyGraph: AnalysisDto['ast'] = { nodes: [], truncated: false }
  let output = $state(strings.noOutput)
  let activeTab = $state('diagnostics')
  let reveal = $state<LocationDto | null>(null)
  let executionId = $state<string | null>(null)
  let revision = $state(0)
  let busy = $derived(
    status === 'analyzing' ||
      status === 'running' ||
      executionId !== null ||
      nativeBusy,
  )
  let errorCount = $derived(
    diagnostics.filter((item) => item.severity === 'error').length,
  )
  let statusView = $derived(
    nativeBusy
      ? { label: strings.generating, variant: 'secondary' as const, spin: true }
      : status === 'analyzing'
        ? { label: strings.analyzing, variant: 'secondary' as const, spin: true }
        : status === 'running'
          ? { label: strings.running, variant: 'secondary' as const, spin: true }
          : status === 'failed'
            ? { label: strings.failed, variant: 'destructive' as const, spin: false }
            : status === 'cancelled'
              ? { label: strings.cancelled, variant: 'outline' as const, spin: false }
              : { label: strings.ready, variant: 'outline' as const, spin: false },
  )

  function invalidate(value: string) {
    source = value
    revision += 1
    diagnostics = []
    tokens = []
    symbols = []
    ast = { nodes: [], truncated: false }
    semanticAst = null
    semanticStack = null
    bytecode = { rows: [], truncated: false }
    nativeInspectionRevision = null
    reveal = null
    output = strings.noOutput
    if (!busy) setStatus('ready')
  }
  function setStatus(value: Status) {
    status = value
  }
  function showDiagnostics(values: DiagnosticDto[]) {
    diagnostics = values
    activeTab = 'diagnostics'
  }
  function navigate(location: LocationDto) {
    reveal = { ...location }
  }
  function chooseExample(id: string) {
    exampleId = id
    if (busy || id === loadedExampleId) return
    if (source !== loadedSource) {
      replaceOpen = true
      return
    }
    replaceExample()
  }
  function replaceExample() {
    loadedExampleId = exampleId
    replaceOpen = false
    loadedSource = selectedExample.source
    virtualPath = selectedExample.path
    invalidate(selectedExample.source)
  }
  function downloadCode() {
    const url = URL.createObjectURL(
      new Blob([source], { type: 'text/plain;charset=utf-8' }),
    )
    const anchor = document.createElement('a')
    anchor.href = url
    anchor.download = virtualPath.split(/[\\/]/).pop() || 'main.itd'
    anchor.click()
    setTimeout(() => URL.revokeObjectURL(url), 1000)
  }

  async function analyze() {
    if (busy) return
    const requestRevision = revision
    setStatus('analyzing')
    try {
      const result = await analyzeSource(source, virtualPath)
      if (requestRevision !== revision) {
        setStatus('ready')
        return
      }
      diagnostics = result.diagnostics
      tokens = result.tokens
      symbols = result.symbols
      ast = result.ast
      semanticAst = result.semanticAst
      semanticStack = result.semanticStack
      bytecode = result.bytecode
      setStatus(
        result.diagnostics.some((item) => item.severity === 'error')
          ? 'failed'
          : 'ready',
      )
    } catch (error: unknown) {
      if (requestRevision !== revision) {
        setStatus('ready')
        return
      }
      fail(error)
    }
  }
  async function generateNative() {
    if (busy) return
    const requestRevision = revision
    const requestPath = virtualPath
    nativeBusy = true
    try {
      const result = await inspectNative(source, requestPath)
      if (requestRevision !== revision || requestPath !== virtualPath) return
      nativeInspection = result
      nativeInspectionRevision = requestRevision
      activeTab = 'native'
    } catch (error: unknown) {
      if (requestRevision !== revision || requestPath !== virtualPath) return
      nativeInspection = {
        quadruples: [],
        truncated: false,
        assembly: null,
        diagnostics: [
          {
            code: 'NATIVE_INSPECTION',
            severity: 'error',
            message: commandErrorMessage(error),
            location: {
              file: requestPath,
              start: 0,
              end: 0,
              line: 1,
              column: 1,
            },
          },
        ],
      }
      nativeInspectionRevision = requestRevision
    } finally {
      nativeBusy = false
    }
  }
  async function run() {
    if (busy) return
    const requestRevision = revision
    const requestPath = virtualPath
    executionId = crypto.randomUUID()
    setStatus('running')
    output = strings.noOutput
    diagnostics = []
    bytecode = { rows: [], truncated: false }
    try {
      const result = await runSource(source, requestPath, executionId)
      if (requestRevision !== revision || requestPath !== virtualPath) {
        setStatus('ready')
        return
      }
      bytecode = result.bytecode
      output = result.output || strings.noOutput
      showDiagnostics(result.diagnostics)
      setStatus(
        result.diagnostics.some((item) => item.code === 'E5004')
          ? 'cancelled'
          : result.diagnostics.some((item) => item.severity === 'error')
            ? 'failed'
            : 'ready',
      )
    } catch (error: unknown) {
      if (requestRevision === revision) fail(error)
    } finally {
      executionId = null
      if (requestRevision !== revision) setStatus('ready')
    }
  }
  async function stop() {
    if (!executionId) return
    try {
      await cancelRun(executionId)
      setStatus('cancelled')
    } catch (error: unknown) {
      fail(error)
    }
  }
  function handleShortcut(event: KeyboardEvent) {
    if (event.key !== 'Enter' || !(event.metaKey || event.ctrlKey)) return
    event.preventDefault()
    event.stopPropagation()
    if (event.shiftKey) analyze()
    else run()
  }
  function fail(error: unknown) {
    output = commandErrorMessage(error)
    setStatus('failed')
  }
</script>

<svelte:head><title>{strings.title}</title></svelte:head>
<svelte:window onkeydowncapture={handleShortcut} />
<div class="flex min-h-dvh flex-col lg:h-dvh">
  <header
    class="flex flex-wrap items-center gap-3 border-b bg-card px-4 py-3"
    aria-label={strings.actions}
  >
    <div class="mr-auto flex items-center gap-3">
      <h1 class="text-base font-semibold">{strings.title}</h1>
      <Badge variant={statusView.variant} role="status" aria-live="polite">
        {#if statusView.spin}<LoaderCircle class="animate-spin" />{/if}
        {statusView.label}
      </Badge>
    </div>
    <Select.Root
      type="single"
      bind:value={exampleId}
      onValueChange={chooseExample}
      disabled={busy}
    >
      <Select.Trigger class="w-64" aria-label={strings.examples}>
        <span data-slot="select-value" class="min-w-0"
          ><BookOpen class="text-muted-foreground" /><span class="truncate"
            >{selectedExample.title}</span
          ></span
        >
      </Select.Trigger>
      <Select.Content class="max-w-sm">
        <Select.Label>{strings.examples}</Select.Label>
        {#each examples as example (example.id)}
          <Select.Item value={example.id} label={example.title}>
            <span class="grid gap-0.5 whitespace-normal">
              <span>{example.title}</span>
              <span class="text-xs text-muted-foreground"
                >{example.description}</span
              >
            </span>
          </Select.Item>
        {/each}
      </Select.Content>
    </Select.Root>
    <div class="flex flex-wrap gap-2">
      <Button
        variant="outline"
        onclick={analyze}
        disabled={busy}
        title={`${strings.analyze} (⇧${runShortcut})`}
        ><ScanLine />{strings.analyze}</Button
      >
      <Button onclick={run} disabled={busy}
        ><Play />{strings.run}<kbd
          class="ml-1 font-sans text-xs text-primary-foreground/70"
          >{runShortcut}</kbd
        ></Button
      >
      <Button variant="outline" onclick={generateNative} disabled={busy}
        ><Cpu />{strings.generateArm64}</Button
      >
      <Button
        variant={executionId ? 'destructive' : 'outline'}
        onclick={stop}
        disabled={!executionId}
        ><Square />{strings.stop}</Button
      >
    </div>
  </header>

  <AlertDialog.Root
    bind:open={replaceOpen}
    onOpenChange={(open) => {
      if (!open) exampleId = loadedExampleId
    }}
  >
    <AlertDialog.Content>
      <AlertDialog.Header>
        <AlertDialog.Title>{strings.loadExample}</AlertDialog.Title>
        <AlertDialog.Description>{strings.replacePrompt}</AlertDialog.Description>
      </AlertDialog.Header>
      <AlertDialog.Footer>
        <AlertDialog.Cancel>{strings.keepChanges}</AlertDialog.Cancel>
        <Button variant="outline" onclick={downloadCode}
          >{strings.downloadCode}</Button
        >
        <AlertDialog.Action onclick={replaceExample}
          >{strings.replaceCode}</AlertDialog.Action
        >
      </AlertDialog.Footer>
    </AlertDialog.Content>
  </AlertDialog.Root>

  <main
    class="grid min-h-0 flex-1 gap-4 p-4 lg:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]"
  >
    <div class="flex min-h-0 min-w-0 flex-col gap-4">
      <Card.Root size="sm" class="min-w-0 lg:min-h-0 lg:flex-1">
        <Card.Header>
          <Card.Title
            ><h2 class="flex items-center gap-2">
              <FileCode class="size-4 text-muted-foreground" />{strings.source}
            </h2></Card.Title
          >
          <Card.Action>
            <Label for="virtual-path" class="sr-only"
              >{strings.virtualPath}</Label
            >
            <Input
              id="virtual-path"
              class="h-8 w-48 font-mono md:text-xs"
              bind:value={virtualPath}
              disabled={busy}
              oninput={() => invalidate(source)}
            />
          </Card.Action>
        </Card.Header>
        <Card.Content class="flex min-h-0 flex-1 flex-col">
          <div
            class="h-112 overflow-hidden rounded-md border lg:h-auto lg:min-h-0 lg:flex-1"
          >
            <Editor
              bind:source
              {diagnostics}
              onChange={invalidate}
              {reveal}
              label={strings.source}
            />
          </div>
        </Card.Content>
      </Card.Root>

      <Card.Root size="sm" class="min-w-0 shrink-0">
        <Card.Header>
          <Card.Title
            ><h2 class="flex items-center gap-2">
              <Terminal class="size-4 text-muted-foreground" />{strings.output}
            </h2></Card.Title
          >
        </Card.Header>
        <Card.Content
          class={source === loadedSource
            ? 'grid gap-3 sm:grid-cols-2'
            : 'grid gap-3'}
        >
          <section aria-label={strings.programOutput} class="grid min-w-0 gap-1.5">
            <h3 class="text-xs font-medium text-muted-foreground">
              {strings.programOutput}
            </h3>
            <ScrollArea class="h-36 rounded-md border bg-background">
              <pre
                class="whitespace-pre-wrap break-words p-3 font-mono text-sm leading-relaxed"
                aria-live="polite">{output}</pre>
            </ScrollArea>
          </section>
          {#if source === loadedSource}
            <section
              aria-label={strings.expectedOutput}
              class="grid min-w-0 gap-1.5"
            >
              <h3 class="truncate text-xs font-medium text-muted-foreground">
                {strings.expectedOutput} · {loadedExample.title}
              </h3>
              <ScrollArea class="h-36 rounded-md border bg-muted/40">
                <pre
                  class="whitespace-pre-wrap break-words p-3 font-mono text-sm leading-relaxed text-muted-foreground">{loadedExample.expected}</pre>
              </ScrollArea>
            </section>
          {/if}
        </Card.Content>
      </Card.Root>
    </div>

    <Card.Root size="sm" class="min-w-0 lg:min-h-0">
      <Card.Header>
        <Card.Title><h2>{strings.analysisResults}</h2></Card.Title>
        <Card.Action
          ><Badge variant="secondary">{tokens.length} {strings.tokens}</Badge
          ></Card.Action
        >
      </Card.Header>
      <Card.Content class="flex min-h-0 flex-1 flex-col">
        <Tabs.Root bind:value={activeTab} class="min-h-0 flex-1 gap-3">
          <Tabs.List
            class="w-full justify-start overflow-x-auto"
            aria-label={strings.analysisResults}
          >
            <Tabs.Trigger value="diagnostics"
              >{strings.diagnostics}{#if errorCount}<Badge
                  variant="destructive"
                  class="h-4 px-1.5">{errorCount}</Badge
                >{/if}</Tabs.Trigger
            >
            <Tabs.Trigger value="symbols">{strings.symbols}</Tabs.Trigger>
            <Tabs.Trigger value="ast">{strings.ast}</Tabs.Trigger>
            <Tabs.Trigger value="semantic-stack"
              >{strings.semanticStack}</Tabs.Trigger
            >
            <Tabs.Trigger value="bytecode">{strings.bytecode}</Tabs.Trigger>
            <Tabs.Trigger value="native">{strings.nativeInspection}</Tabs.Trigger>
          </Tabs.List>
          <Tabs.Content value="semantic-stack" class="h-112 lg:h-auto lg:min-h-0">
            <ScrollArea class="h-full">
              {#key semanticStack}
                <SemanticStack trace={semanticStack} onSelect={navigate} />
              {/key}
            </ScrollArea>
          </Tabs.Content>
          <Tabs.Content value="diagnostics" class="h-112 lg:h-auto lg:min-h-0">
            <ScrollArea class="h-full">
              {#if diagnostics.length}
                <ol class="divide-y rounded-md border">
                  {#each diagnostics as diagnostic}
                    <li>
                      <Button
                        variant="ghost"
                        class="h-auto w-full items-start justify-start gap-3 whitespace-normal rounded-none px-3 py-2.5 text-left"
                        onclick={() => navigate(diagnostic.location)}
                      >
                        {#if diagnostic.severity === 'error'}
                          <CircleX
                            class="mt-0.5 text-destructive"
                            aria-label={strings.errorSeverity}
                          />
                        {:else}
                          <TriangleAlert
                            class="mt-0.5 text-muted-foreground"
                            aria-label={strings.warningSeverity}
                          />
                        {/if}
                        <span class="grid min-w-0 gap-1">
                          <span class="break-words font-normal leading-snug"
                            >{diagnostic.message}</span
                          >
                          <span
                            class="break-all font-mono text-xs font-normal text-muted-foreground"
                            >{diagnostic.code} · {diagnostic.location.file}:{diagnostic
                              .location.line}:{diagnostic.location.column}</span
                          >
                        </span>
                      </Button>
                    </li>
                  {/each}
                </ol>
              {:else}
                <p class="py-12 text-center text-sm text-muted-foreground">
                  {strings.noDiagnostics}
                </p>
              {/if}
            </ScrollArea>
          </Tabs.Content>
          <Tabs.Content value="symbols" class="h-112 lg:h-auto lg:min-h-0">
            <ScrollArea class="h-full" orientation="both">
              {#if symbols.length}
                <Table.Root>
                  <Table.Header
                    ><Table.Row
                      ><Table.Head>{strings.symbolName}</Table.Head><Table.Head
                        >{strings.symbolKind}</Table.Head
                      ><Table.Head>{strings.symbolType}</Table.Head></Table.Row
                    ></Table.Header
                  >
                  <Table.Body
                    >{#each symbols as symbol}<Table.Row
                        ><Table.Cell class="font-mono">{symbol.name}</Table.Cell
                        ><Table.Cell>{symbol.kind}</Table.Cell><Table.Cell
                          class="font-mono">{symbol.ty}</Table.Cell
                        ></Table.Row
                      >{/each}</Table.Body
                  >
                </Table.Root>
              {:else}<p class="py-12 text-center text-sm text-muted-foreground">
                  {strings.noSymbols}
                </p>{/if}
            </ScrollArea>
          </Tabs.Content>
          <Tabs.Content
            value="ast"
            class="h-112 overflow-hidden rounded-md border lg:h-auto lg:min-h-0"
          >
            <Tabs.Root
              bind:value={treeView}
              class="flex h-full min-h-0 flex-col gap-0"
            >
              <Tabs.List
                aria-label={strings.treeViews}
                class="m-2 shrink-0 self-start"
              >
                <Tabs.Trigger value="syntax">{strings.syntaxTree}</Tabs.Trigger>
                <Tabs.Trigger value="semantic"
                  >{strings.semanticTree}</Tabs.Trigger
                >
              </Tabs.List>
              <Tabs.Content value="syntax" class="min-h-0 flex-1">
                {#if activeTab === 'ast' && treeView === 'syntax'}
                  <AstGraph
                    graph={ast}
                    onSelect={navigate}
                    emptyLabel={strings.noAst}
                    truncatedLabel={strings.astTruncated}
                    title={strings.syntaxTitle}
                    expandLabel={strings.expandSyntax}
                  />
                {/if}
              </Tabs.Content>
              <Tabs.Content value="semantic" class="min-h-0 flex-1">
                {#if activeTab === 'ast' && treeView === 'semantic'}
                  <div class="flex h-full min-h-0 flex-col">
                    <p class="px-3 pb-2 text-sm text-muted-foreground">
                      {strings.semanticHelp}
                    </p>
                    <div class="min-h-0 flex-1">
                      <AstGraph
                        graph={semanticAst ?? emptyGraph}
                        onSelect={navigate}
                        emptyLabel={strings.noSemanticAst}
                        truncatedLabel={strings.semanticTruncated}
                        title={strings.semanticTitle}
                        expandLabel={strings.expandSemantic}
                        help={strings.semanticHelp + ' ' + strings.astHelp}
                      />
                    </div>
                  </div>
                {/if}
              </Tabs.Content>
            </Tabs.Root>
          </Tabs.Content>
          <Tabs.Content
            value="bytecode"
            class="h-112 overflow-hidden rounded-md border lg:h-auto lg:min-h-0"
          >
            <BytecodeView {bytecode} onSelect={navigate} />
          </Tabs.Content>
          <Tabs.Content
            value="native"
            class="h-112 overflow-hidden rounded-md border lg:h-auto lg:min-h-0"
          >
            <NativeView
              inspection={nativeInspectionRevision === revision
                ? nativeInspection
                : null}
              onSelect={navigate}
            />
          </Tabs.Content>
        </Tabs.Root>
      </Card.Content>
    </Card.Root>
  </main>
</div>
