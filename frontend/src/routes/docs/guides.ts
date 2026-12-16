/** Guides shown on the /docs template, grouped. `file` must exist in the repository's docs/ folder. */
export interface Guide {
  /** i18n key suffix: `tpl.docs.<id>` (title) and `tpl.docs.<id>x` (summary). */
  id: string;
  file: string;
}

export interface GuideSection {
  /** i18n key of the section title. */
  title: string;
  guides: Guide[];
}

export const GUIDE_SECTIONS: GuideSection[] = [
  {
    title: 'tpl.docs.sectionStart',
    guides: [
      { id: 'd03', file: '03-duplicating-to-a-product.md' },
      { id: 'd05', file: '05-creating-an-app.md' },
      { id: 'd19', file: '19-bundled-templates.md' }
    ]
  },
  {
    title: 'tpl.docs.sectionBuild',
    guides: [
      { id: 'd06', file: '06-adding-a-menu.md' },
      { id: 'd18', file: '18-variants-and-modules.md' },
      { id: 'd01', file: '01-architecture.md' }
    ]
  },
  {
    title: 'tpl.docs.sectionReference',
    guides: [
      { id: 'd04', file: '04-app-toml-reference.md' },
      { id: 'd09', file: '09-backend-contract.md' },
      { id: 'd08', file: '08-error-codes.md' },
      { id: 'd02', file: '02-security.md' }
    ]
  },
  {
    title: 'tpl.docs.sectionPlatforms',
    guides: [
      { id: 'd10', file: '10-android-build-guide.md' },
      { id: 'd12', file: '12-android-mobile-layout.md' }
    ]
  }
];
