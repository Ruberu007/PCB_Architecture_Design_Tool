import { AssistantBar } from '../../assistant/AssistantPanel';
import { version } from '../../../package.json';
import { FirstRunSetup } from './FirstRunSetup';
import { AboutAcknowledgements } from './AboutAcknowledgements';
import { Outlet, useLocation, Link } from 'react-router-dom';
import {
  ChevronRight,
  CircuitBoard,
  Settings2,
  ArrowLeft,
  ArrowRight,
  Menu,
  X,
  FlaskConical,
  RefreshCw,
} from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { navigation, workflowGroups } from '../../routes/navigation';
import { useWorkspace } from '../../hooks/workspace-context';
import { useAi } from '../../hooks/ai-context';
import { runtime } from '../../config';
import { DEMO_PROJECT_ID } from '../../data/demo/workspace';
import { providerNames } from '../../types/ai';
import { StatusBadge } from '../common/StatusBadge';
import { PageHelp } from '../engineering/PageHelp';
import { StageGate } from '../engineering/StageGate';
import { StageMark } from '../engineering/StageMark';
import { useStageProgress } from '../../progress/progress-context';
import { stageGuides, type StageState } from '../../progress/stages';
import { Button } from '../common/Button';

/** One mark for a menu group: what still needs work wins over what is finished. */
function groupState(states: StageState[]): StageState | undefined {
  const order: StageState[] = ['current', 'outdated', 'unknown', 'open'];
  const found = order.find((state) => states.includes(state));
  if (found) return found;
  const required = states.filter((state) => state !== 'optional');
  return required.find((state) => state === 'locked') || required[0];
}

export function AppShell() {
  const progress = useStageProgress();
  const stateOf = (path: string) => progress.statuses.find((s) => s.path === path)?.state;
  const workspace = useWorkspace();
  const ai = useAi();
  const { search, pathname } = useLocation();
  const currentPath = pathname + search;
  const currentGroup = workflowGroups.find((g) => g.paths.includes(currentPath));
  const active = navigation.find((item) => item.path === currentPath) || navigation[0];
  const [sidebarOpen, setSidebarOpen] = useState(false);
  const [narrow, setNarrow] = useState(() => window.innerWidth <= 820);
  useEffect(() => {
    const resize = () => {
      setNarrow(window.innerWidth <= 820);
    };
    window.addEventListener('resize', resize);
    return () => window.removeEventListener('resize', resize);
  }, []);
  const sidebarRef = useRef<HTMLElement>(null);
  useEffect(() => {
    if (!sidebarOpen) return;
    const previous = document.activeElement as HTMLElement | null;
    sidebarRef.current?.querySelector<HTMLElement>('button, summary, a')?.focus();
    return () => {
      if (previous?.isConnected) previous.focus();
    };
  }, [sidebarOpen]);
  const [collapsed, setCollapsed] = useState(false);
  const selectedId = workspace.project?.id || 'new';
  const stageIndex = stageGuides.findIndex((guide) => guide.path === currentPath);
  const previous = stageGuides[stageIndex - 1];
  const following = stageIndex >= 0 ? stageGuides[stageIndex + 1] : undefined;
  const labelOf = (path: string) => navigation.find((item) => item.path === path)?.label;
  const nextGroup = workflowGroups.find(
    (g) => progress.next && g.paths.includes(progress.next.path),
  );
  return (
    <div className={`app-shell ${collapsed ? 'shell-collapsed' : ''}`}>
      <FirstRunSetup />
      <a
        className="skip-link"
        href="#workspace-main"
        onClick={(event) => {
          event.preventDefault();
          document.getElementById('workspace-main')?.focus();
        }}
      >
        Skip to the page content
      </a>
      <header className="app-topbar">
        <div className="app-brand">
          <CircuitBoard size={24} aria-hidden="true" />
          <span>
            PCB Architect <b>AI</b>
          </span>
          <span className="version-label">v{version}</span>
        </div>
        <Button
          className="mobile-menu"
          variant="ghost"
          size="icon"
          onClick={() => setSidebarOpen(!sidebarOpen)}
          aria-label={sidebarOpen ? 'Close navigation' : 'Open navigation'}
          aria-expanded={sidebarOpen}
        >
          {sidebarOpen ? <X size={18} /> : <Menu size={18} />}
        </Button>
        <div className="project-switcher">
          <label htmlFor="project-switch">Project</label>
          <select
            id="project-switch"
            value={selectedId}
            onChange={(e) => workspace.selectProject(e.target.value)}
          >
            {!runtime.demoMode && <option value="new">New project…</option>}
            {workspace.projects.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name}
              </option>
            ))}
            <option value={DEMO_PROJECT_ID}>Demo: Wearable GPS Tracker</option>
          </select>
        </div>
        <Link className="ai-indicator" to="/ai-settings">
          <span
            className={`connection-dot ${ai.connection === 'CONNECTED' ? 'connected' : ai.connection === 'CONFIGURATION_ERROR' ? 'failed' : ''}`}
          />
          <div>
            <strong>
              {ai.config?.config
                ? `${providerNames[ai.config.config.provider]} / ${ai.config.config.model}`
                : runtime.demoMode
                  ? 'AI is off in the preview'
                  : 'AI is not connected'}
            </strong>
            <small>
              {runtime.demoMode
                ? 'Demo only'
                : ai.connection === 'CONNECTED'
                  ? 'Connected'
                  : ai.connection === 'TESTING'
                    ? 'Testing…'
                    : ai.connection === 'CONFIGURATION_ERROR'
                      ? 'Connection problem'
                      : ai.config?.config
                        ? 'Saved, not tested yet'
                        : 'Select to connect'}
            </small>
          </div>
        </Link>
        <Button asChild variant="ghost" size="icon">
          <Link to="/ai-settings" aria-label="Open AI settings">
            <Settings2 size={18} />
          </Link>
        </Button>
      </header>
      {sidebarOpen && (
        <button
          className="nav-backdrop"
          aria-label="Close navigation"
          onClick={() => setSidebarOpen(false)}
        />
      )}
      <aside
        ref={sidebarRef}
        inert={narrow && !sidebarOpen}
        className={`app-sidebar ${sidebarOpen ? 'sidebar-open' : ''}`}
        aria-label="Application sidebar"
        onKeyDown={(event) => {
          if (event.key === 'Escape') setSidebarOpen(false);
          if (event.key === 'Tab' && sidebarOpen) {
            const controls = [
              ...(sidebarRef.current?.querySelectorAll<HTMLElement>('button, summary, a[href]') ||
                []),
            ].filter((el) => el.getClientRects().length);
            const first = controls[0],
              last = controls.at(-1);
            if (event.shiftKey && document.activeElement === first) {
              event.preventDefault();
              last?.focus();
            } else if (!event.shiftKey && document.activeElement === last) {
              event.preventDefault();
              first?.focus();
            }
          }
        }}
      >
        <button className="drawer-close" onClick={() => setSidebarOpen(false)}>
          Close navigation
        </button>
        <nav aria-label="Engineering navigation">
          {workflowGroups.map((group) => {
            const items = group.paths
              .map((path) => navigation.find((item) => item.path === path))
              .filter((item) => item !== undefined);
            const link = (item: (typeof items)[number], label: string, single = false) => (
              <Link
                key={item.path}
                to={item.path}
                title={label}
                aria-current={currentPath === item.path ? 'page' : undefined}
                className={`nav-item ${single ? 'nav-single' : ''} ${currentPath === item.path ? 'nav-active' : ''}`}
                onClick={() => setSidebarOpen(false)}
              >
                <item.icon size={16} aria-hidden="true" />
                <span className="nav-label">{label}</span>
                <StageMark state={stateOf(item.path)} />
              </Link>
            );
            if (items.length === 1) return link(items[0], group.label, true);
            const states = group.paths.map(stateOf).filter((state) => state !== undefined);
            return (
              <details
                className="nav-group"
                key={group.label}
                open={collapsed || group === currentGroup || group === nextGroup || undefined}
              >
                <summary className="nav-group-label" title={group.label}>
                  <span className="nav-label">
                    {collapsed ? group.label.split('.')[0] : group.label}
                  </span>
                  <StageMark state={groupState(states)} />
                </summary>
                {items.map((item) => link(item, item.label))}
              </details>
            );
          })}
        </nav>
        <button
          className="sidebar-collapse"
          onClick={() => setCollapsed(!collapsed)}
          aria-label={collapsed ? 'Expand sidebar' : 'Collapse sidebar'}
          aria-expanded={!collapsed}
        >
          {collapsed ? '→' : '← Make menu smaller'}
        </button>
      </aside>
      <main className="app-main" id="workspace-main" tabIndex={-1}>
        {pathname !== '/' && (
          <nav className="workspace-breadcrumb" aria-label="Breadcrumb">
            <Link to="/">{workspace.project?.name || 'New project'}</Link>
            <ChevronRight size={14} aria-hidden="true" />
            <span>{currentGroup?.label}</span>
            {currentGroup && currentGroup.paths.length > 1 && (
              <>
                <ChevronRight size={14} aria-hidden="true" />
                <strong>{active.label}</strong>
              </>
            )}
          </nav>
        )}
        <div className="page-heading">
          <div>
            <h1>{active.title}</h1>
            <p>{active.description}</p>
          </div>
          <div className="page-actions">
            {workspace.isDemo && <StatusBadge status="DEMO_DATA" label="Demo workspace" />}
            <PageHelp key={currentPath} path={currentPath} title={active.title} />
          </div>
        </div>
        {workspace.error && (
          <div role="alert" className="error-banner">
            <span>{workspace.error}</span>
            <Button
              size="small"
              onClick={() => void workspace.refreshProjects()}
              disabled={workspace.loading}
            >
              <RefreshCw size={13} />
              Try again
            </Button>
            <Button size="small" onClick={() => workspace.selectProject(DEMO_PROJECT_ID)}>
              <FlaskConical size={13} />
              Open demo
            </Button>
          </div>
        )}
        {workspace.notice && (
          <div role="status" className="notice-banner">
            <span>{workspace.notice}</span>
            <Button
              variant="ghost"
              size="icon"
              onClick={() => workspace.notify('')}
              aria-label="Dismiss notification"
            >
              <X size={14} />
            </Button>
          </div>
        )}
        <div className="page-content" key={selectedId}>
          <StageGate key={currentPath} path={currentPath}>
            <AssistantBar />
            <Outlet />
          </StageGate>
        </div>
        {stageIndex >= 0 && (
          <nav className="stage-steps" aria-label="Stages">
            {previous ? (
              <Button asChild variant="ghost">
                <Link to={previous.path}>
                  <ArrowLeft size={16} aria-hidden="true" />
                  Back: {labelOf(previous.path)}
                </Link>
              </Button>
            ) : (
              <span />
            )}
            {following && (
              <Button asChild variant={stateOf(currentPath) === 'done' ? 'primary' : 'secondary'}>
                <Link to={following.path}>
                  Next: {labelOf(following.path)}
                  <ArrowRight size={16} aria-hidden="true" />
                </Link>
              </Button>
            )}
          </nav>
        )}
        <footer className="workspace-footer">
          <span>
            {runtime.demoMode
              ? 'Preview only. Nothing is saved.'
              : 'Your projects are stored on this computer.'}
          </span>
          <span>AI suggestions are drafts. An engineer must review them.</span>
          <AboutAcknowledgements />
        </footer>
      </main>
    </div>
  );
}
