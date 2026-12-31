import { lazy, Suspense } from 'react';
import { HashRouter, Navigate, Route, Routes } from 'react-router-dom';
import { WorkspaceProvider } from './hooks/WorkspaceProvider';
import { RequirementSessionProvider } from './hooks/RequirementSessionProvider';
import { AiSessionProvider } from './hooks/AiSessionProvider';
import { StageProgressProvider } from './progress/StageProgressProvider';
import { AssistantProvider } from './assistant/AssistantProvider';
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
const ComponentsPage = lazy(() =>
  import('./pages/ComponentsPage').then((module) => ({ default: module.ComponentsPage })),
);
const ComponentSelectionPage = lazy(() =>
  import('./pages/ComponentSelectionPage').then((module) => ({
    default: module.ComponentSelectionPage,
  })),
);
const VerificationPage = lazy(() =>
  import('./pages/VerificationPage').then((module) => ({ default: module.VerificationPage })),
);
const TraceabilityPage = lazy(() =>
  import('./pages/TraceabilityPage').then((module) => ({ default: module.TraceabilityPage })),
);
const AiSettingsPage = lazy(() =>
  import('./pages/AiSettingsPage').then((module) => ({ default: module.AiSettingsPage })),
);
const ProjectSettingsPage = lazy(() =>
  import('./pages/ProjectSettingsPage').then((module) => ({ default: module.ProjectSettingsPage })),
);
const SystemDiagramPage = lazy(() => import('./pages/SystemDiagramPage'));
const PowerArchitecturePage = lazy(() => import('./pages/PowerArchitecturePage'));
export function App() {
  return (
    <HashRouter>
      <WorkspaceProvider>
        <AiSessionProvider>
          <RequirementSessionProvider>
            <StageProgressProvider>
              <AssistantProvider>
                <Suspense
                  fallback={
                    <div className="route-loading" role="status">
                      Loading…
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
                      <Route
                        path="reference-architectures"
                        element={<ReferenceArchitecturesPage />}
                      />
                      <Route
                        path="architecture-comparison"
                        element={<ArchitectureComparisonPage />}
                      />
                      <Route path="functional-blocks" element={<FunctionalBlocksPage />} />
                      <Route path="power-architecture" element={<PowerArchitecturePage />} />
                      <Route path="components" element={<ComponentsPage />} />
                      <Route path="component-selection" element={<ComponentSelectionPage />} />
                      <Route path="verification" element={<VerificationPage />} />
                      <Route path="traceability" element={<TraceabilityPage />} />
                      <Route
                        path="final-engineering-package"
                        element={<SystemDiagramPage packageOnly />}
                      />
                      <Route path="system-diagram" element={<SystemDiagramPage />} />
                      <Route path="ai-settings" element={<AiSettingsPage />} />
                      <Route path="project-settings" element={<ProjectSettingsPage />} />
                      <Route path="*" element={<Navigate to="/" replace />} />
                    </Route>
                  </Routes>
                </Suspense>
              </AssistantProvider>
            </StageProgressProvider>
          </RequirementSessionProvider>
        </AiSessionProvider>
      </WorkspaceProvider>
    </HashRouter>
  );
}
