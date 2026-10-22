import { lazy, Suspense } from 'react';
import { HashRouter, Navigate, Route, Routes } from 'react-router-dom';
import { WorkspaceProvider } from './hooks/WorkspaceProvider';
import { RequirementSessionProvider } from './hooks/RequirementSessionProvider';
import { AiSessionProvider } from './hooks/AiSessionProvider';
import { AppShell } from './components/layout/AppShell';
import { DashboardPage } from './pages/DashboardPage';
import { RequirementsPage } from './pages/RequirementsPage';
import { EngineeringRequirementsPage } from './pages/EngineeringRequirementsPage';
const ReferenceArchitecturesPage = lazy(() =>
  import('./pages/ReferenceArchitecturesPage').then((module) => ({
    default: module.ReferenceArchitecturesPage,
  })),
);
const ArchitectureComparisonPage = lazy(() =>
  import('./pages/ArchitectureComparisonPage').then((module) => ({
    default: module.ArchitectureComparisonPage,
  })),
);
const FunctionalBlocksPage = lazy(() =>
  import('./pages/FunctionalBlocksPage').then((m) => ({ default: m.FunctionalBlocksPage })),
);
import { ComponentsPage } from './pages/ComponentsPage';
import { ComponentSelectionPage } from './pages/ComponentSelectionPage';
import { VerificationPage } from './pages/VerificationPage';
import { TraceabilityPage } from './pages/TraceabilityPage';
import { AiSettingsPage } from './pages/AiSettingsPage';
import { ProjectSettingsPage } from './pages/ProjectSettingsPage';
const SystemDiagramPage = lazy(() => import('./pages/SystemDiagramPage'));
const PowerArchitecturePage = lazy(() => import('./pages/PowerArchitecturePage'));
export function App() {
  return (
    <HashRouter>
      <WorkspaceProvider>
        <AiSessionProvider>
          <RequirementSessionProvider>
            <Suspense
              fallback={
                <div className="route-loading" role="status">
                  Loading engineering workspace…
                </div>
              }
            >
              <Routes>
                <Route element={<AppShell />}>
                  <Route index element={<DashboardPage />} />
                  <Route path="requirements" element={<RequirementsPage />} />
                  <Route
                    path="engineering-requirements"
                    element={<EngineeringRequirementsPage />}
                  />
                  <Route path="reference-architectures" element={<ReferenceArchitecturesPage />} />
                  <Route path="architecture-comparison" element={<ArchitectureComparisonPage />} />
                  <Route path="functional-blocks" element={<FunctionalBlocksPage />} />
                  <Route path="power-architecture" element={<PowerArchitecturePage />} />
                  <Route path="components" element={<ComponentsPage />} />
                  <Route path="component-selection" element={<ComponentSelectionPage />} />
                  <Route path="verification" element={<VerificationPage />} />
                  <Route path="traceability" element={<TraceabilityPage />} />
                  <Route path="system-diagram" element={<SystemDiagramPage />} />
                  <Route path="ai-settings" element={<AiSettingsPage />} />
                  <Route path="project-settings" element={<ProjectSettingsPage />} />
                  <Route path="*" element={<Navigate to="/" replace />} />
                </Route>
              </Routes>
            </Suspense>
          </RequirementSessionProvider>
        </AiSessionProvider>
      </WorkspaceProvider>
    </HashRouter>
  );
}
