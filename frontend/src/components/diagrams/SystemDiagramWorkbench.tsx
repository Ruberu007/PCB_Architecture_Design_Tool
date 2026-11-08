import { DiagramInspector } from './DiagramInspector';
import { useState } from 'react';
import { Link } from 'react-router-dom';
import {
  ReactFlow,
  Background,
  Controls,
  MiniMap,
  useNodesState,
  MarkerType,
  NodeResizer,
  Handle,
  Position,
  type Node,
  type NodeProps,
  type Viewport,
} from '@xyflow/react';
import '@xyflow/react/dist/style.css';
import { diagramApi } from '../../api/diagrams';
import { useDiagramWorkspace } from '../../hooks/useDiagramWorkspace';
import {
  diagramTypes,
  type Diagram,
  type DiagramDetail,
  type DiagramLayout,
} from '../../types/diagrams';
type PresentationNode = Node<{ label: string; kind: string; status: string }, 'artifact'>;
function Artifact({ data, selected }: NodeProps<PresentationNode>) {
  return (
    <div
      className="engineering-node"
      data-node-kind={data.kind}
      style={{ width: '100%', height: '100%' }}
    >
      <NodeResizer isVisible={selected} minWidth={180} minHeight={80} />
      <Handle type="target" position={Position.Left} />
      <small>{data.kind}</small>
      <strong>{data.label}</strong>
      <small>{data.status}</small>
      <Handle type="source" position={Position.Right} />
    </div>
  );
}
const nodeTypes = { artifact: Artifact };
function nodeOverlay(n: Diagram['nodes'][number], overlay: string): string {
  if (overlay === 'Verification')
    return n.verification.map(([id, s]) => `${id}: ${s}`).join(' · ') || 'NOT VERIFIED';
  if (overlay === 'Traceability')
    return n.traceability.map(([id, s]) => `${id}: ${s}`).join(' · ') || 'NOT TRACEABLE';
  if (overlay === 'Completeness')
    return (
      n.completeness_states?.map(([id, state]) => `${id}: ${state}`).join(' · ') ||
      `${n.finding_ids.length} linked findings — completeness NOT VERIFIED`
    );
  if (overlay === 'Evidence')
    return (
      n.evidence_reviews?.map(([id, status]) => `${id}: ${status}`).join(' · ') ||
      'MISSING EVIDENCE REFERENCE'
    );
  if (overlay === 'Power')
    return n.node_type.startsWith('POWER_')
      ? 'Recorded power attributes — inspect values and provenance'
      : 'Supply mapping NOT VERIFIED — inspect M6 allocation';
  return n.artifact.lifecycle_status;
}
function Canvas({
  d,
  overlay,
  onSelect,
  onLayout,
}: {
  d: Diagram;
  overlay: string;
  onSelect: (id: string) => void;
  onLayout: (l: DiagramLayout) => void;
}) {
  const [nodes, , onNodesChange] = useNodesState<PresentationNode>(
    d.nodes.map((n) => ({
      id: n.id,
      type: 'artifact',
      position: d.layout.positions[n.id] || { x: 0, y: 0 },
      style: {
        width: d.layout.positions[n.id]?.width || 260,
        height: d.layout.positions[n.id]?.height || 110,
        opacity: d.layout.styles?.[n.id] === 'MUTED' ? 0.5 : 1,
        border: d.layout.styles?.[n.id] === 'EMPHASIS' ? '3px solid #b66b18' : undefined,
      },
      data: {
        label: n.artifact.title,
        kind: n.node_type,
        status: nodeOverlay(n, overlay),
      },
    })),
  );
  const [workingLayout, setWorkingLayout] = useState(d.layout);
  const [viewport, setViewport] = useState<Viewport>(d.layout.viewport);
  const [note, setNote] = useState('');
  const [scope, setScope] = useState(d.layout.navigation_path?.at(-1) || '');
  const [collapsed, setCollapsed] = useState(d.layout.collapsed_groups);
  function groupContains(id: string, nodeId: string, seen = new Set<string>()): boolean {
    if (seen.has(id)) return false;
    seen.add(id);
    const group = d.layout.groups.find((g) => g.id === id);
    return (
      !!group &&
      (group.artifact_ids.includes(nodeId) ||
        d.layout.groups
          .filter((g) => g.parent_id === id)
          .some((g) => groupContains(g.id, nodeId, seen)))
    );
  }
  const visible = nodes.filter((n) => {
    if (
      d.layout.groups.some((g) => collapsed.includes(`group:${g.id}`) && groupContains(g.id, n.id))
    )
      return false;
    if (scope.startsWith('group:')) return groupContains(scope.slice(6), n.id);
    if (
      d.layout.visible_layers.length &&
      !d.layout.visible_layers.includes(d.nodes.find((m) => m.id === n.id)!.node_type)
    )
      return false;

    const model = d.nodes.find((m) => m.id === n.id);
    if (model?.parent_node_id && collapsed.includes(model.parent_node_id)) return false;
    if (!scope) return true;
    let at = model;
    const seen = new Set<string>();
    while (at && !seen.has(at.id)) {
      if (at.id === scope) return true;
      seen.add(at.id);
      at = d.nodes.find((m) => m.id === at?.parent_node_id);
    }
    return false;
  });
  function capture(mode = d.layout.mode) {
    const positions = { ...d.layout.positions };
    for (const n of nodes) {
      positions[n.id] = {
        x: n.position.x,
        y: n.position.y,
        width: n.measured?.width || Number(n.style?.width) || 260,
        height: n.measured?.height || Number(n.style?.height) || 110,
      };
    }
    const next = {
      ...workingLayout,
      mode,
      positions,
      viewport,
      collapsed_groups: collapsed,
      navigation_path: scope ? [scope] : [],
    };
    setWorkingLayout(next);
    onLayout(next);
  }

  return (
    <>
      <div className="toolbar">
        <button
          onClick={() => {
            setScope('');
            setCollapsed([]);
          }}
        >
          Expand all / Return to system
        </button>
        <button
          onClick={() =>
            setCollapsed(
              d.nodes
                .filter((n) => d.nodes.some((c) => c.parent_node_id === n.id))
                .map((n) => n.id),
            )
          }
        >
          Collapse all
        </button>
        <label>
          Open subsystem
          <select value={scope} onChange={(e) => setScope(e.target.value)}>
            <option value="">System</option>
            {d.layout.groups.map((g) => (
              <option key={g.id} value={`group:${g.id}`}>
                Presentation group: {g.name}
              </option>
            ))}
            {d.nodes
              .filter((n) => d.nodes.some((c) => c.parent_node_id === n.id))
              .map((n) => (
                <option key={n.id} value={n.id}>
                  {n.artifact.title}
                </option>
              ))}
          </select>
        </label>
        <button onClick={() => capture('MANUAL')}>Capture layout</button>
        <small>Drag nodes; select a node to resize. Capture, then Save Layout.</small>
      </div>
      <div style={{ height: 620, border: '1px solid #52677d' }}>
        <ReactFlow
          nodes={[
            ...visible.map((n) => {
              const model = d.nodes.find((m) => m.id === n.id)!;
              return {
                ...n,
                data: {
                  ...n.data,
                  status: nodeOverlay(model, overlay),
                },
              };
            }),
            ...workingLayout.annotations.map((a) => ({
              id: `note:${a.id}`,
              type: 'artifact' as const,
              position: a.position,
              draggable: false,
              data: { label: a.text, kind: 'ENGINEERING_NOTE', status: 'PRESENTATION ONLY' },
            })),
          ]}
          edges={d.edges.map((e) => ({
            id: e.id,
            source: e.source_node_id,
            target: e.target_node_id,
            label: e.label,
            type:
              d.layout.edge_routes?.[e.id] === 'STRAIGHT'
                ? 'straight'
                : d.layout.edge_routes?.[e.id] === 'SMOOTH_STEP'
                  ? 'smoothstep'
                  : 'default',
            markerEnd: { type: MarkerType.ArrowClosed },
            style: { strokeDasharray: e.edge_type === 'ANNOTATION' ? '5 5' : undefined },
          }))}
          nodeTypes={nodeTypes}
          onNodesChange={onNodesChange}
          onNodeClick={(_, n) => onSelect(n.id)}
          onEdgeClick={(_, e) => onSelect(e.id)}
          defaultViewport={d.layout.viewport}
          onMoveEnd={(_, v) => setViewport(v)}
          minZoom={0.05}
          maxZoom={4}
        >
          <Background />
          <Controls />
          <MiniMap />
        </ReactFlow>
      </div>
      <label>
        Engineering annotation
        <input value={note} onChange={(e) => setNote(e.target.value)} />
      </label>
      <button
        disabled={!note.trim()}
        onClick={() => {
          const next = {
            ...workingLayout,
            annotations: [
              ...workingLayout.annotations,
              {
                id: crypto.randomUUID(),
                text: note,
                position: { x: 40, y: 40, width: 500, height: 50 },
              },
            ],
          };
          setWorkingLayout(next);
          onLayout(next);
          setNote('');
        }}
      >
        Add presentation note
      </button>
    </>
  );
}
export default function SystemDiagramWorkbench({
  projectId,
  packageOnly = false,
}: {
  projectId: string;
  packageOnly?: boolean;
}) {
  const w = useDiagramWorkspace(projectId);
  const [type, setType] = useState<string>('SYSTEM_OVERVIEW');
  const [detail, setDetail] = useState<DiagramDetail | null>(null);
  const [actor, setActor] = useState('');
  const [rationale, setRationale] = useState('');
  const [ack, setAck] = useState(false);
  const [decision, setDecision] = useState('ACCEPT_WITH_EXCEPTIONS');
  const [overlay, setOverlay] = useState('Verification');
  const [selected, setSelected] = useState('');
  const [layout, setLayout] = useState<DiagramLayout | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [message, setMessage] = useState('');
  const [advice, setAdvice] = useState<unknown>(null);
  const d = detail?.diagram;
  const current = w.data?.diagrams
    .filter(
      (v) =>
        v.diagram_type === type &&
        v.lifecycle_status !== 'STALE' &&
        v.source_fingerprint === w.data?.fingerprint,
    )
    .sort((a, b) => {
      const time = (d: Diagram) => {
        const epoch = Number.parseFloat(d.created_at);
        return d.created_at.includes('since Unix epoch')
          ? epoch * 1000
          : Date.parse(d.created_at) || 0;
      };
      return time(b) - time(a) || b.revision - a.revision || b.id.localeCompare(a.id);
    })[0];
  async function run(fn: () => Promise<unknown>, msg: string) {
    if (busy) return;
    setBusy(true);
    setError('');
    try {
      await fn();
      w.refresh();
      setMessage(msg);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Operation failed');
    } finally {
      setBusy(false);
    }
  }
  function body(input: unknown) {
    return {
      expected_fingerprint: w.data?.fingerprint,
      expected_revision: d?.revision ?? null,
      actor,
      input,
    };
  }
  async function load(id: string) {
    const v = await diagramApi.detail(projectId, id);
    setDetail(v);
    setLayout(null);
    setSelected('');
  }
  const reviewInput = { decision, rationale, acknowledge_boundaries: ack };
  if (!w.data)
    return (
      <section>
        <h1>System Diagram</h1>
        {w.error ? <p role="alert">{w.error}</p> : <p>Loading source baselines…</p>}
        <button onClick={w.refresh}>Retry</button>
      </section>
    );
  return (
    <section className="diagram-workbench">
      <h2>{packageOnly ? 'Engineering handoff workspace' : 'System diagram workspace'}</h2>
      <p>
        {w.data.project_name} ·{' '}
        {w.data.prerequisite_met ? 'CURRENT SOURCE BASELINES' : 'REVIEW REQUIRED'}
      </p>
      <p className="engineering-note">
        Architecture approval is not production readiness. Functional connections are not verified
        electrical nets. UNKNOWN ≠ PASS.
      </p>
      <p>{w.data.message}</p>
      <label>
        Engineer label
        <input value={actor} onChange={(e) => setActor(e.target.value)} />
      </label>
      {!packageOnly && (
        <>
          <div className="toolbar">
            <label>
              Diagram type
              <select
                value={type}
                onChange={(e) => {
                  setType(e.target.value);
                  setDetail(null);
                  setLayout(null);
                }}
              >
                {diagramTypes.map((t) => (
                  <option key={t}>{t}</option>
                ))}
              </select>
            </label>
            <button
              disabled={busy || !actor.trim()}
              onClick={() =>
                void run(async () => {
                  const result = (await diagramApi.mutate(projectId, 'diagrams/generate', {
                    ...body({ diagram_type: type, diagram_id: current?.id || null }),
                    expected_revision: current?.revision ?? null,
                  })) as Diagram;
                  await load(result.id);
                }, 'Diagram generated from source artifacts.')
              }
            >
              {current ? 'Regenerate Diagram' : 'Generate Diagram'}
            </button>
            {current && (
              <button onClick={() => void run(() => load(current.id), 'Diagram loaded.')}>
                Open current revision {current.revision}
              </button>
            )}
          </div>
          {(error || w.error) && <p role="alert">{error || w.error}</p>}
          {message && <p role="status">{message}</p>}
          {d && (
            <>
              <h2>
                {d.name} · revision {d.revision}
              </h2>
              <p>
                {detail.validation.status} · {d.lifecycle_status}
              </p>
              {detail.validation.issues.map((i) => (
                <p key={i}>{i}</p>
              ))}
              <label>
                Status overlay
                <select value={overlay} onChange={(e) => setOverlay(e.target.value)}>
                  {[
                    'Verification',
                    'Completeness',
                    'Traceability',
                    'Evidence',
                    'Power',
                    'Lifecycle',
                  ].map((s) => (
                    <option key={s}>{s}</option>
                  ))}
                </select>
              </label>
              <div className="diagram-panels">
                <aside className="diagram-layers" aria-label="Diagram artifacts">
                  <h3>Artifacts</h3>
                  {d.nodes.length ? (
                    d.nodes.map((node) => (
                      <button
                        key={node.id}
                        aria-pressed={selected === node.id}
                        onClick={() => setSelected(node.id)}
                      >
                        <span className="mono">{node.node_type}</span>
                        <strong>{node.artifact.title}</strong>
                      </button>
                    ))
                  ) : (
                    <p>No source artifacts available.</p>
                  )}
                </aside>
                <div className="diagram-canvas-column">
                  <Canvas
                    key={`${d.id}:${d.revision}`}
                    d={d}
                    overlay={overlay}
                    onSelect={setSelected}
                    onLayout={setLayout}
                  />
                </div>
                <aside
                  className="diagram-inspector-column"
                  aria-label="Selected engineering artifact"
                >
                  {selected ? (
                    <DiagramInspector detail={detail} selected={selected} />
                  ) : (
                    <p>Select an artifact or connection to inspect recorded evidence and status.</p>
                  )}
                </aside>
              </div>
              <div className="toolbar">
                {['LEFT_TO_RIGHT', 'TOP_TO_BOTTOM', 'HIERARCHICAL', 'POWER_TREE'].map((mode) => (
                  <button
                    key={mode}
                    disabled={busy || !actor}
                    onClick={() =>
                      void run(async () => {
                        await diagramApi.mutate(
                          projectId,
                          `diagrams/${d.id}/auto-layout`,
                          body(mode),
                        );
                        await load(d.id);
                      }, 'Automatic layout saved as new revision.')
                    }
                  >
                    Auto Layout {mode}
                  </button>
                ))}
                <button
                  disabled={busy || !actor || !layout}
                  onClick={() =>
                    void run(async () => {
                      await diagramApi.mutate(
                        projectId,
                        `diagrams/${d.id}/layout`,
                        body(layout),
                        'PATCH',
                      );
                      await load(d.id);
                    }, 'Layout saved as a new immutable revision.')
                  }
                >
                  Save Layout
                </button>
                <button
                  onClick={() =>
                    void run(async () => {
                      const v = (await diagramApi.mutate(
                        projectId,
                        `diagrams/${d.id}/validate`,
                        undefined,
                      )) as DiagramDetail['validation'];
                      setDetail({ ...detail, validation: v });
                    }, 'References validated.')
                  }
                >
                  Validate Diagram
                </button>
              </div>
              <p>
                Legend: FUNCTIONAL_BLOCK · SELECTED_COMPONENT · POWER_SOURCE · POWER_RAIL ·
                INTERFACE. Dashed links are allocation/presentation associations. Status labels
                preserve underlying results.
              </p>
              <h3>Inspect artifact or relationship</h3>
              <select
                aria-label="Inspect source record"
                value={selected}
                onChange={(e) => setSelected(e.target.value)}
              >
                <option value="">Select a node or edge</option>
                {d.nodes.map((n) => (
                  <option key={n.id} value={n.id}>
                    {n.artifact.title}
                  </option>
                ))}
                {d.edges.map((e) => (
                  <option key={e.id} value={e.id}>
                    {e.label} {e.id}
                  </option>
                ))}
              </select>

              {selected && (
                <details>
                  <summary>Raw source record</summary>
                  <pre style={{ maxHeight: 400, overflow: 'auto', whiteSpace: 'pre-wrap' }}>
                    {JSON.stringify(
                      d.nodes.find((n) => n.id === selected) ||
                        d.edges.find((e) => e.id === selected),
                      null,
                      2,
                    )}
                  </pre>
                </details>
              )}
              <p>
                <Link to="/functional-blocks">Open functional architecture</Link> ·{' '}
                <Link to="/power-architecture">Open power calculations</Link> ·{' '}
                <Link to="/component-selection">Open component allocations</Link>
              </p>
              <p>
                <Link to="/traceability">Open engineering traceability</Link> ·{' '}
                <Link to="/verification">Open verification and completeness</Link> ·{' '}
                <Link to="/components">Open components</Link>
              </p>
              <details>
                <summary>Source evidence, requirements, verification and findings</summary>
                <pre style={{ maxHeight: 400, overflow: 'auto' }}>
                  {JSON.stringify(detail.source, null, 2)}
                </pre>
              </details>
              <details>
                <summary>Advanced layout: groups, routing, styles and engineering notes</summary>
                <p>
                  Presentation only. Group parents must be acyclic; artifact IDs must exist. Styles:
                  DEFAULT, EMPHASIS, MUTED. Routes: BEZIER, SMOOTH_STEP, STRAIGHT.
                </p>
                <textarea
                  aria-label="Advanced layout JSON"
                  style={{ width: '100%', height: 240 }}
                  defaultValue={JSON.stringify(layout || d.layout, null, 2)}
                  onBlur={(e) => {
                    try {
                      setLayout(JSON.parse(e.target.value) as DiagramLayout);
                      setError('');
                    } catch {
                      setError('Invalid layout JSON');
                    }
                  }}
                />
              </details>
              <button
                disabled={busy || !actor}
                onClick={() =>
                  void run(
                    async () =>
                      setAdvice(
                        await diagramApi.mutate(
                          projectId,
                          `diagrams/${d.id}/presentation-ai`,
                          body({}),
                        ),
                      ),
                    'Presentation suggestion requires human review.',
                  )
                }
              >
                Suggest Presentation (AI)
              </button>
              {advice != null && (
                <pre style={{ maxHeight: 300, overflow: 'auto' }}>
                  {JSON.stringify(advice, null, 2)}
                </pre>
              )}
              <h2>Engineering Review</h2>
              <label>
                Decision
                <select value={decision} onChange={(e) => setDecision(e.target.value)}>
                  {['APPROVE', 'ACCEPT_WITH_EXCEPTIONS', 'REQUEST_CHANGES', 'REJECT'].map((v) => (
                    <option key={v}>{v}</option>
                  ))}
                </select>
              </label>
              <label>
                Rationale
                <textarea value={rationale} onChange={(e) => setRationale(e.target.value)} />
              </label>
              <label>
                <input type="checkbox" checked={ack} onChange={(e) => setAck(e.target.checked)} />I
                acknowledge this approves architecture presentation, not schematics, electrical nets
                or production readiness.
              </label>
              <button
                disabled={busy || !actor || rationale.trim().length < 8}
                onClick={() =>
                  void run(
                    () =>
                      diagramApi.mutate(projectId, `diagrams/${d.id}/review`, body(reviewInput)),
                    'Presentation review recorded.',
                  )
                }
              >
                Record Presentation Review
              </button>
              <button
                disabled={busy || !ack || !w.data.prerequisite_met}
                onClick={() =>
                  void run(
                    () =>
                      diagramApi.mutate(projectId, `diagrams/${d.id}/approve`, body(reviewInput)),
                    'Diagram baseline approval recorded.',
                  )
                }
              >
                Approve Diagram Baseline
              </button>
              <h3>Export diagram</h3>
              {['svg', 'png', 'json', 'csv'].map((format) => (
                <button
                  key={format}
                  disabled={busy}
                  onClick={() =>
                    void run(
                      () =>
                        diagramApi.download(
                          projectId,
                          `diagrams/${d.id}/export?format=${format}&revision=${d.revision}`,
                          `${d.name}.${format}`,
                        ),
                      `${format.toUpperCase()} downloaded.`,
                    )
                  }
                >
                  {format.toUpperCase()}
                </button>
              ))}
            </>
          )}
        </>
      )}
      <button onClick={w.refresh}>Refresh architecture and package status</button>
      <h2>Final Architecture Package</h2>
      {packageOnly && (
        <>
          <label className="form-field">
            Engineering rationale
            <textarea value={rationale} onChange={(e) => setRationale(e.target.value)} />
          </label>
          <label>
            <input type="checkbox" checked={ack} onChange={(e) => setAck(e.target.checked)} /> I
            acknowledge architecture approval is not manufacturing readiness.
          </label>
          <p>
            Complete diagram reviews in <Link to="/system-diagram">System Diagrams</Link> before
            final approval.
          </p>
        </>
      )}
      <p>
        Five current approved diagram types are required. All unresolved issues and source outcomes
        remain in the frozen package.
      </p>
      <button
        disabled={busy || !actor || !ack}
        onClick={() =>
          void run(
            () => diagramApi.mutate(projectId, 'architecture/finalize', body(reviewInput)),
            'Final architecture baseline frozen.',
          )
        }
      >
        Approve Final Architecture Baseline
      </button>
      <button
        disabled={busy || !actor}
        onClick={() =>
          void run(
            () => diagramApi.mutate(projectId, 'engineering-package/generate', body({})),
            'Engineering package queued; status updates automatically.',
          )
        }
      >
        Generate Engineering Package
      </button>
      <pre style={{ maxHeight: 260, overflow: 'auto' }}>
        {JSON.stringify(
          w.data.final_baselines.map((b) => ({
            id: b.id,
            version: b.version,
            status: b.approval_status,
            handoff: b.handoff_readiness,
          })),
          null,
          2,
        )}
      </pre>
      {w.data.packages.map((p) => (
        <div key={p.id}>
          Package {p.package_version}: {p.generation_status}{' '}
          {['pdf', 'zip', 'json'].map((f) => (
            <button
              disabled={busy || p.generation_status !== 'COMPLETED'}
              key={f}
              onClick={() =>
                void run(
                  () =>
                    diagramApi.download(
                      projectId,
                      `engineering-package/${p.id}/download?format=${f}`,
                      `architecture-package.${f}`,
                    ),
                  `${f} downloaded.`,
                )
              }
            >
              Export {f.toUpperCase()}
            </button>
          ))}
        </div>
      ))}
      <details>
        <summary>Review history</summary>
        <pre>{JSON.stringify(w.data.reviews, null, 2)}</pre>
      </details>
    </section>
  );
}
