export interface PageHelp {
  steps: string[];
  words: [term: string, meaning: string][];
}
/** Short help for each stage. Terms match the words shown on the page. */
export const pageHelp: Record<string, PageHelp> = {
  '/requirements': {
    steps: [
      'Enter a project name and describe the product.',
      'Select “Create project”.',
      'Select “Create project and start the AI”. The AI writes the requirement list, and you approve it on the Home page.',
    ],
    words: [
      ['Requirement', 'One thing the product must do, or a limit it must respect.'],
      ['Draft', 'A suggestion. Later stages ignore it until you approve it.'],
    ],
  },
  '/engineering-requirements': {
    steps: [
      'Read each requirement and correct it if needed.',
      'Set a priority. A requirement without a priority cannot be approved.',
      'Approve or reject every requirement. You can select several and approve them together.',
    ],
    words: [
      ['Approved', 'You accept the requirement. It is not a test result.'],
      ['Verified', 'Later checks and evidence show that the design meets the requirement.'],
      ['Target', 'The value to reach, for example 3.3 V or 24 hours.'],
      ['AI inferred', 'The AI assumed this. It was not written in your text.'],
    ],
  },
  '/reference-architectures': {
    steps: [
      'Select the approved requirements you want to research.',
      'Paste links to manufacturer datasheets or design guides, then import them.',
      'Review each source and approve the useful ones.',
    ],
    words: [
      ['Reference design', 'An example circuit or block diagram published by a manufacturer.'],
      ['Evidence', 'A quoted sentence or value from a source document.'],
    ],
  },
  '/architecture-comparison': {
    steps: [
      'Create at least two architecture candidates.',
      'Create a comparison and evaluate it.',
      'Select one architecture and write the reason.',
    ],
    words: [
      ['Architecture', 'The main building blocks of the system and how they work together.'],
      ['Eligibility', 'Whether a candidate can meet all mandatory requirements.'],
      ['Weight', 'How important a criterion is for the score.'],
    ],
  },
  '/functional-blocks': {
    steps: [
      'Add the functions the board needs, for example charging, sensing or radio.',
      'Assign each approved requirement to a block.',
      'Validate, then approve the baseline.',
    ],
    words: [
      ['Functional block', 'A job the board must do. It is not a part yet.'],
      ['Allocation', 'The link that says which block meets which requirement.'],
      ['Baseline', 'A saved, approved version. Later stages use this version.'],
    ],
  },
  '/power-architecture': {
    steps: [
      'Add power sources, voltage rails, conversion stages, loads, modes and current profiles.',
      'Add a source selection to say which source is used. Then add a scenario and tick the active stages and paths.',
      'Approve your inputs. The calculation uses only approved inputs.',
      'Calculate the power budget and validate it.',
      'Review the warnings, then approve the power architecture.',
    ],
    words: [
      ['Rail', 'A supply voltage on the board, for example 3.3 V.'],
      ['Conversion stage', 'A regulator or converter that makes one voltage from another.'],
      ['Load', 'Anything that uses current from a rail.'],
      ['Scenario', 'What runs at the same time, and for how much of the time.'],
      [
        'Quiescent current',
        'The current a converter uses for itself. If it is empty, the power result stays unknown.',
      ],
      ['Margin', 'The extra capacity left above what the design needs.'],
    ],
  },
  '/components': {
    steps: [
      'Choose a functional block and generate the search criteria.',
      'Import or search for parts, then compare them.',
      'Review each candidate and record the reviewed list.',
    ],
    words: [
      ['Candidate', 'A part that could be used. It is not selected yet.'],
      ['MPN', 'Manufacturer part number: the exact order code.'],
      ['Identity confirmed', 'A manufacturer document shows this exact part number.'],
    ],
  },
  '/component-selection': {
    steps: [
      'Select one reviewed candidate for each block.',
      'Resolve the listed issues, or record an exception with a reason.',
      'Validate, then approve the component architecture.',
    ],
    words: [
      ['Exception', 'A known problem that you accept. It stays visible in the report.'],
      ['Alternative', 'A second part you could use instead.'],
    ],
  },
  '/verification': {
    steps: [
      'Generate a plan for each approved requirement.',
      'Run the verification and review every result.',
      'Approve the verification report.',
    ],
    words: [
      ['Verification', 'Checking the design against each requirement with evidence.'],
      ['Not verified', 'There is not enough evidence yet. It does not mean passed or failed.'],
    ],
  },
  '/verification?view=completeness': {
    steps: [
      'Run the check to list functions that may be missing.',
      'Decide each finding: fix it, or accept the risk with a reason.',
      'Approve the review.',
    ],
    words: [
      ['Finding', 'A possible gap in the hardware that needs your decision.'],
      ['Dependency', 'Something one function needs from another, such as a clock or a supply.'],
    ],
  },
  '/traceability': {
    steps: [
      'Check the matrix: each requirement should lead to a block, a part and a check.',
      'Review open issues.',
      'Approve the traceability assessment in the Review tab.',
    ],
    words: [
      ['Traceability', 'The path from a requirement to the block, part and check that cover it.'],
      ['Change impact', 'The records that need a new review if you change something.'],
    ],
  },
  '/system-diagram': {
    steps: [
      'Enter your name and generate each of the five diagrams.',
      'Arrange the diagram if you want, and save the layout.',
      'Record a review, then approve the diagram.',
    ],
    words: [
      ['Revision', 'A saved version of a diagram. Every change creates a new one.'],
      ['Stale', 'The project changed after this diagram was made. Generate it again.'],
    ],
  },
  '/final-engineering-package': {
    steps: [
      'Approve the final architecture and give a reason.',
      'Create the package.',
      'Download it as PDF, ZIP or JSON.',
    ],
    words: [
      ['Final architecture', 'The approved design with all five diagrams, fixed as one version.'],
      ['Package', 'The report, diagrams and data for the schematic design team.'],
    ],
  },
};
