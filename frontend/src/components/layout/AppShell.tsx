import { version } from '../../../package.json';
import { FirstRunSetup } from './FirstRunSetup';
import { AboutAcknowledgements } from './AboutAcknowledgements';
import { Outlet, useLocation, Link } from 'react-router-dom';
import {
  ChevronRight,
  CircuitBoard,
  Settings2,
  FolderPlus,
  Menu,
  X,
  HardDrive,
  FlaskConical,
  RefreshCw,
  ShieldCheck,
} from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { navigation, workflowGroups } from '../../routes/navigation';
import { useWorkspace } from '../../hooks/workspace-context';
import { useAi } from '../../hooks/ai-context';
import { runtime } from '../../config';
import { DEMO_PROJECT_ID } from '../../data/demo/workspace';
import { providerNames } from '../../types/ai';
import { StatusBadge } from '../common/StatusBadge';
import { Button } from '../common/Button';

export function AppShell() {
  const workspace = useWorkspace();
  const ai = useAi();
  const { pathname, search } = useLocation();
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
        Skip to engineering workspace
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
          <label htmlFor="project-switch">PROJECT</label>
          <select
            id="project-switch"
            value={selectedId}
            onChange={(e) => workspace.selectProject(e.target.value)}
          >
            {!runtime.demoMode && <option value="new">New project / draft</option>}
            {workspace.projects.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name}
              </option>
            ))}
            <option value={DEMO_PROJECT_ID}>DEMO · Wearable GPS Tracker</option>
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
                  ? 'AI · preview mode'
                  : 'AI · not configured'}
            </strong>
            <small>
              {runtime.demoMode
                ? 'No backend connection'
                : ai.connection === 'CONNECTED'
                  ? 'Connection test passed · this session'
                  : ai.connection === 'TESTING'
                    ? 'Testing connection…'
                    : 'Disconnected / not tested'}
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
        <button
          className="sidebar-collapse"
          onClick={() => setCollapsed(!collapsed)}
          aria-label={collapsed ? 'Expand sidebar' : 'Collapse sidebar'}
          aria-expanded={!collapsed}
        >
          {collapsed ? '→' : '← Collapse navigation'}
        </button>
        <div className="sidebar-project">
          <span className="sidebar-overline">ENGINEERING WORKSPACE</span>
          <strong>{workspace.project?.name || 'Untitled project'}</strong>
          <span>
            {workspace.isDemo
              ? 'Demo session · synthetic data'
              : 'Local project · engineer review required'}
          </span>
        </div>
        <nav aria-label="Engineering navigation">
          {workflowGroups.map((group) => (
            <details
              className="nav-group"
              key={group.label}
              open={collapsed || group === currentGroup || undefined}
            >
              <summary className="nav-group-label" title={group.label}>
                {collapsed ? group.label.split('.')[0] : group.label}
              </summary>
              {group.paths
                .map((path) => navigation.find((item) => item.path === path))
                .filter((item) => item !== undefined)
                .map((item) => (
                  <Link
                    key={item.path}
                    to={item.path}
                    title={item.label}
                    aria-current={currentPath === item.path ? 'page' : undefined}
                    className={`nav-item ${currentPath === item.path ? 'nav-active' : ''}`}
                    onClick={() => setSidebarOpen(false)}
                  >
                    <item.icon size={16} aria-hidden="true" />
                    <span className="nav-label">{item.label}</span>
                  </Link>
                ))}
            </details>
          ))}
        </nav>
        <div className="sidebar-bottom">
          <div>
            <HardDrive size={15} />
            <span>{runtime.demoMode ? 'Frontend preview' : 'Local engineering workspace'}</span>
          </div>
          <small>Evidence-backed engineering</small>
          <div className="sidebar-principle">
            <ShieldCheck size={15} />
            <span>Engineer-controlled decisions</span>
          </div>
        </div>
      </aside>
      <main className="app-main" id="workspace-main" tabIndex={-1}>
        <div className="workspace-breadcrumb">
          <Link to="/">Project</Link>
          <ChevronRight size={12} />
          <span>{workspace.project?.name || 'New project'}</span>
          <ChevronRight size={12} />
          <span>{currentGroup?.label}</span>
          <ChevronRight size={12} />
          <strong>{active.label}</strong>
        </div>
        <div className="page-heading">
          <div>
            <div className="page-eyebrow">
              {active.number
                ? currentGroup?.label.toUpperCase() || `ENGINEERING STAGE ${active.number}`
                : active.group === 'system'
                  ? 'WORKSPACE CONFIGURATION'
                  : 'PROJECT OVERVIEW'}
            </div>
            <h1>{active.title}</h1>
            <p>{active.description}</p>
          </div>
          <div className="page-actions">
            {workspace.isDemo && <StatusBadge status="DEMO_DATA" label="Demo workspace" />}
            {pathname === '/' && (
              <Button asChild variant="primary">
                <Link to="/requirements">
                  <FolderPlus size={15} />
                  {workspace.project ? 'Review requirements' : 'Create project'}
                </Link>
              </Button>
            )}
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
              Retry backend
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
        <div className="stage-context" aria-label="Engineering context">
          <span>
            Project verification:{' '}
            <StatusBadge status={workspace.project?.verification_state || 'NOT_AVAILABLE'} />
          </span>
          <span>Baseline approval: inspect the recorded stage review.</span>
          <Link to="/project-settings">Project actions</Link>
        </div>
        <div className="page-content" key={selectedId}>
          <Outlet />
        </div>
        <nav className="workflow-links" aria-label="Related engineering workspaces">
          {(currentGroup?.paths || [])
            .filter((path) => path !== currentPath)
            .map((path) => (
              <Link key={path} to={path}>
                {navigation.find((item) => item.path === path)?.label}
              </Link>
            ))}
          {pathname !== '/traceability' && (
            <Link to="/traceability">Inspect traceability relationships</Link>
          )}
          {pathname !== '/system-diagram' && (
            <Link to="/system-diagram">Inspect system diagrams</Link>
          )}
        </nav>
        <footer className="workspace-footer">
          <span>
            <span className="connection-dot" />
            {runtime.demoMode ? 'Preview · no backend requests' : 'Local engineering services'}
          </span>
          <span>AI suggestions require evidence and engineer review.</span>
          <AboutAcknowledgements />
        </footer>
      </main>
    </div>
  );
}
