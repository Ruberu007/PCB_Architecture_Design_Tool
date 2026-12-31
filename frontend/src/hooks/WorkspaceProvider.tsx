import { useCallback, useEffect, useState, type ReactNode } from 'react';
import { projectsApi } from '../api/projects';
import { runtime } from '../config';
import {
  DEMO_PROJECT_ID,
  demoComponents,
  demoProject,
  demoRequirements,
} from '../data/demo/workspace';
import type { CreateProject, HumanDecision, Project, ProjectMetadata } from '../types/domain';
import { WorkspaceContext, type DraftVersion } from './workspace-context';

const emptyDraft: CreateProject = { name: '', description: '', natural_language_requirements: '' };
const defaultMetadata: ProjectMetadata = {
  version: '0.1',
  targetApplication: '',
  targetMarket: '',
  targetRegion: '',
  createdDate: null,
  lastModified: null,
  status: 'DRAFT',
};

export function WorkspaceProvider({ children }: { children: ReactNode }) {
  const [projects, setProjects] = useState<Project[]>([]);
  const [selectedId, setSelectedId] = useState(runtime.demoMode ? DEMO_PROJECT_ID : 'new');
  const [loading, setLoading] = useState(!runtime.demoMode);
  const [error, setError] = useState('');
  const [notice, notify] = useState('');
  const [drafts, setDrafts] = useState<Record<string, CreateProject>>({});
  const [versions, setVersions] = useState<DraftVersion[]>([]);
  const [lineages, setLineages] = useState<Record<string, string>>({});
  const [requirements, setRequirements] = useState(demoRequirements);
  const [comparisonIds, setComparisonIds] = useState(['ARCH-001', 'ARCH-002']);
  const [selectedArchitectureId, selectArchitecture] = useState<string | null>(null);
  const [decisions, setDecisions] = useState<Record<string, HumanDecision>>({});
  const [allMetadata, setAllMetadata] = useState<Record<string, ProjectMetadata>>({});

  const refreshProjects = useCallback(async () => {
    if (runtime.demoMode) return;
    setLoading(true);
    setError('');
    try {
      const list = await projectsApi.list();
      setProjects(list);
      setSelectedId((current) => (current === 'new' && list.length ? list[0].id : current));
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not load projects.');
    } finally {
      setLoading(false);
    }
  }, []);
  useEffect(() => {
    if (runtime.demoMode) return;
    let active = true;
    void projectsApi
      .list()
      .then((list) => {
        if (!active) return;
        setProjects(list);
        setSelectedId((current) => (current === 'new' && list.length ? list[0].id : current));
      })
      .catch((cause: unknown) => {
        if (active) setError(cause instanceof Error ? cause.message : 'Could not load projects.');
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, []);
  const isDemo = selectedId === DEMO_PROJECT_ID;
  const project = isDemo ? demoProject : projects.find((value) => value.id === selectedId) || null;
  const draft =
    drafts[selectedId] ||
    (project
      ? {
          name: project.name,
          description: project.description,
          natural_language_requirements: project.natural_language_requirements,
        }
      : emptyDraft);

  const draftChanged =
    !project ||
    draft.name !== project.name ||
    draft.description !== project.description ||
    draft.natural_language_requirements !== project.natural_language_requirements;
  const forgetDraft = (id: string) =>
    setDrafts((values) => Object.fromEntries(Object.entries(values).filter(([key]) => key !== id)));

  async function createProject(input: CreateProject) {
    const created = await projectsApi.create(input);
    forgetDraft(selectedId);
    const lineageId = selectedId === 'new' ? created.id : lineages[selectedId] || selectedId;
    setLineages((values) => ({ ...values, [created.id]: lineageId }));
    setProjects((values) => [created, ...values].slice(0, 100));
    setSelectedId(created.id);
    setVersions((values) => [
      {
        id: created.id,
        lineageId,
        name: created.name,
        description: created.description,
        requirements: created.natural_language_requirements,
        savedAt: new Date().toISOString(),
        isDemo: false,
      },
      ...values,
    ]);
    return created;
  }
  function saveDemoDraft() {
    setVersions((values) => [
      {
        id: crypto.randomUUID(),
        lineageId: DEMO_PROJECT_ID,
        name: draft.name,
        description: draft.description,
        requirements: draft.natural_language_requirements,
        savedAt: new Date().toISOString(),
        isDemo: true,
      },
      ...values,
    ]);
    notify('Demo draft captured in this session. Nothing was sent to the backend.');
  }
  function decideComponent(id: string, blockId: string, decision: HumanDecision) {
    setDecisions((values) => {
      const next = { ...values };
      if (decision === 'SELECTED_BY_HUMAN') {
        demoComponents
          .filter((candidate) => candidate.blockId === blockId)
          .forEach((candidate) => {
            if (next[candidate.id] === 'SELECTED_BY_HUMAN') next[candidate.id] = 'UNDECIDED';
          });
      }
      next[id] = decision;
      return next;
    });
  }
  return (
    <WorkspaceContext.Provider
      value={{
        projects,
        project,
        isDemo,
        loading,
        error,
        selectProject: (id) => {
          setSelectedId(id);
          notify('');
        },
        refreshProjects,
        updateProject: async (name, description, requirements) => {
          if (!project || isDemo) throw new Error('Open a saved project first.');
          const updated = await projectsApi.update(project.id, {
            name,
            description,
            ...(requirements === undefined ? {} : { natural_language_requirements: requirements }),
            expected_revision: project.identity_revision ?? 0,
          });
          setProjects((current) => current.map((p) => (p.id === updated.id ? updated : p)));
          if (requirements === undefined)
            // Keep unsaved text in the editor when only the name or description was saved.
            setDrafts((current) =>
              current[updated.id]
                ? {
                    ...current,
                    [updated.id]: {
                      ...current[updated.id],
                      name: updated.name,
                      description: updated.description,
                    },
                  }
                : current,
            );
          else forgetDraft(updated.id);
        },
        draftChanged,
        createProject,
        draft,
        updateDraft: (value) => setDrafts((values) => ({ ...values, [selectedId]: value })),
        versions: versions.filter(
          (version) => version.lineageId === (lineages[selectedId] || selectedId),
        ),
        saveDemoDraft,
        requirements,
        setRequirements,
        comparisonIds,
        setComparisonIds,
        selectedArchitectureId,
        selectArchitecture,
        decisions,
        decideComponent,
        metadata: allMetadata[selectedId] || defaultMetadata,
        saveMetadata: (values) =>
          setAllMetadata((current) => ({
            ...current,
            [selectedId]: { ...values, lastModified: new Date().toISOString() },
          })),
        notice,
        notify,
      }}
    >
      {children}
    </WorkspaceContext.Provider>
  );
}
