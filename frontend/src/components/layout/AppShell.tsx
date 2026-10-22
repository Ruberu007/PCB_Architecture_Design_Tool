import { NavLink, Outlet, useLocation, Link } from 'react-router-dom';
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
import { useState } from 'react';
import { navigation } from '../../routes/navigation';
import { useWorkspace } from '../../hooks/workspace-context';
import { useRequirementWorkspace } from '../../hooks/useRequirementWorkspace';
import { useAi } from '../../hooks/ai-context';
import { runtime } from '../../config';
import { DEMO_PROJECT_ID } from '../../data/demo/workspace';
import { providerNames } from '../../types/ai';
import { StatusBadge } from '../common/StatusBadge';
import { Button } from '../common/Button';

export function AppShell() {
  const workspace = useWorkspace();
  const ai = useAi();
  const liveRequirements = useRequirementWorkspace();
  const { pathname } = useLocation();
  const active = navigation.find((item) => item.path === pathname) || navigation[0];
  const [sidebarOpen, setSidebarOpen] = useState(false);
  const selectedId = workspace.project?.id || 'new';
  return (
    <div className="app-shell">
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
          <span className="version-label">v0.1</span>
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
      <aside
        className={`app-sidebar ${sidebarOpen ? 'sidebar-open' : ''}`}
        aria-label="Application sidebar"
      >
        <div className="sidebar-project">
          <span className="sidebar-overline">ENGINEERING WORKSPACE</span>
          <strong>{workspace.project?.name || 'Untitled project'}</strong>
          <span>
            {workspace.isDemo
              ? 'Demo session · synthetic data'
              : 'Local project · draft requirements'}
          </span>
        </div>
        <nav aria-label="Engineering navigation">
          {['overview', 'workflow', 'system'].map((group) => (
            <div className="nav-group" key={group}>
              {group !== 'overview' && (
                <div className="nav-group-label">
                  {group === 'workflow' ? 'ENGINEERING WORKFLOW' : 'SYSTEM'}
                </div>
              )}
              {navigation
                .filter((item) => item.group === group)
                .map((item) => (
                  <NavLink
                    end={item.path === '/'}
                    key={item.path}
                    to={item.path}
                    className={({ isActive }) => `nav-item ${isActive ? 'nav-active' : ''}`}
                    onClick={() => setSidebarOpen(false)}
                  >
                    <item.icon size={16} aria-hidden="true" />
                    {item.number && <span className="nav-number">{item.number}</span>}
                    <span className="nav-label">{item.label}</span>
                    {item.group === 'workflow' &&
                      (workspace.isDemo ||
                        ![
                          '/reference-architectures',
                          '/architecture-comparison',
                          '/functional-blocks',
                        ].includes(item.path)) && (
                        <StatusBadge
                          status={
                            item.path === '/requirements' &&
                            workspace.draft.natural_language_requirements
                              ? 'REVIEW_REQUIRED'
                              : item.path === '/engineering-requirements' &&
                                  !workspace.isDemo &&
                                  liveRequirements.data.requirements.length
                                ? 'REVIEW_REQUIRED'
                                : 'NOT_STARTED'
                          }
                          compact
                        />
                      )}
                  </NavLink>
                ))}
            </div>
          ))}
        </nav>
        <div className="sidebar-bottom">
          <div>
            <HardDrive size={15} />
            <span>{runtime.demoMode ? 'Frontend preview' : 'Local engineering workspace'}</span>
          </div>
          <small>Milestone 5 · functional architecture</small>
          <div className="sidebar-principle">
            <ShieldCheck size={15} />
            <span>Engineer-controlled decisions</span>
          </div>
        </div>
      </aside>
      <main className="app-main" id="workspace-main" tabIndex={-1}>
        <div className="workspace-breadcrumb">
          Workspace
          <ChevronRight size={12} />
          <span>{workspace.project?.name || 'New project'}</span>
          <ChevronRight size={12} />
          <strong>{active.label}</strong>
        </div>
        <div className="page-heading">
          <div>
            <div className="page-eyebrow">
              {active.number
                ? `ENGINEERING STAGE ${active.number}`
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
        <div className="page-content" key={selectedId}>
          <Outlet />
        </div>
        <footer className="workspace-footer">
          <span>
            <span className="connection-dot" />
            {runtime.demoMode
              ? 'Preview · no backend requests'
              : 'Milestone 5 · functional architecture APIs'}
          </span>
          <span>AI suggestions require evidence and engineer review.</span>
        </footer>
      </main>
    </div>
  );
}
