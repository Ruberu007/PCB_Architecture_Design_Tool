from pathlib import Path
import re,html,json
from reportlab.platypus import SimpleDocTemplate,Paragraph,Spacer,Table,TableStyle,PageBreak,Image,KeepTogether
from reportlab.lib import colors
from reportlab.lib.styles import getSampleStyleSheet,ParagraphStyle
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from PIL import Image as PIL
Q=Path(__file__).resolve().parents[1];S=Path(json.load(open(Q/'environment/runtime.json'))['scratch']);tmp=S/'pdf';tmp.mkdir(exist_ok=True)
font=Path('/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/native/poppler/poppler/fonts')
regular=font/'DejaVuSans.ttf';bold=font/'DejaVuSans-Bold.ttf'
if not bold.exists():bold=regular
pdfmetrics.registerFont(TTFont('QA2Sans',str(regular)));pdfmetrics.registerFont(TTFont('QA2Bold',str(bold)))
pdfmetrics.registerFontFamily('QA2Sans',normal='QA2Sans',bold='QA2Bold',italic='QA2Sans',boldItalic='QA2Bold')
styles=getSampleStyleSheet();styles.add(ParagraphStyle(name='BodyQA',fontName='QA2Sans',fontSize=9.2,leading=13.2,spaceAfter=7,textColor=colors.HexColor('#25394b'),splitLongWords=True));styles.add(ParagraphStyle(name='SectionQA',parent=styles['BodyQA'],fontName='QA2Bold',fontSize=14,leading=18,spaceBefore=15,spaceAfter=9,keepWithNext=True,textColor=colors.HexColor('#176b7c')));styles.add(ParagraphStyle(name='CoverQA',parent=styles['BodyQA'],fontName='QA2Bold',fontSize=25,leading=32,spaceAfter=18,textColor=colors.HexColor('#17364e')));styles.add(ParagraphStyle(name='CellQA',parent=styles['BodyQA'],fontSize=8,leading=11,spaceAfter=0));styles.add(ParagraphStyle(name='HeadQA',parent=styles['CellQA'],fontName='QA2Bold',textColor=colors.white));styles.add(ParagraphStyle(name='CaptionQA',parent=styles['BodyQA'],fontSize=8,leading=11,textColor=colors.HexColor('#526577')))
def fmt(s):
 s=html.escape(s);s=re.sub(r'\*\*(.+?)\*\*',r'<b>\1</b>',s);s=re.sub(r'`([^`]+)`',r'<font name="Courier">\1</font>',s);s=re.sub(r'\[([^\]]+)\]\((https?://[^)]+)\)',r'<link href="\2" color="#176b7c">\1</link>',s);return s
story=[];md=(Q/'reports/PCB_Architect_AI_QA2_Report.md').read_text();lines=md.splitlines();i=0;cover=True
while i<len(lines):
 line=lines[i].strip()
 if not line:i+=1;continue
 if line.startswith('|'):
  rows=[]
  while i<len(lines) and lines[i].strip().startswith('|'):
   row=[x.strip() for x in lines[i].strip().strip('|').split('|')];i+=1
   if all(re.fullmatch(r'[-: ]+',x or ' ') for x in row):continue
   rows.append(row)
  n=len(rows[0]);width=475
  widths={2:[145,330],3:[105,185,185],4:[145,130,100,100]}.get(n,[width/n]*n)
  table=Table([[Paragraph(fmt(x),styles['HeadQA'] if k==0 else styles['CellQA']) for x in row] for k,row in enumerate(rows)],colWidths=widths,repeatRows=1,hAlign='LEFT')
  table.setStyle(TableStyle([('BACKGROUND',(0,0),(-1,0),colors.HexColor('#17364e')),('ROWBACKGROUNDS',(0,1),(-1,-1),[colors.HexColor('#f1f5f8'),colors.white]),('GRID',(0,0),(-1,-1),.35,colors.HexColor('#ced9e3')),('VALIGN',(0,0),(-1,-1),'TOP'),('TOPPADDING',(0,0),(-1,-1),6),('BOTTOMPADDING',(0,0),(-1,-1),6)]));story.append(table);story.append(Spacer(1,8));continue
 if line.startswith('## '):
  if cover:story.append(PageBreak());cover=False
  story.append(Paragraph(fmt(line[3:]),styles['SectionQA']));i+=1;continue
 if line.startswith('# '):story.append(Paragraph(fmt(line[2:]),styles['CoverQA']));i+=1;continue
 if line.startswith('- '):story.append(Paragraph('- '+fmt(line[2:]),styles['BodyQA']));i+=1;continue
 para=[line];i+=1
 while i<len(lines) and lines[i].strip() and not lines[i].lstrip().startswith(('#','|','- ')):para.append(lines[i].strip());i+=1
 story.append(Paragraph(fmt(' '.join(para)),styles['BodyQA']))
story.append(PageBreak());story.append(Paragraph('Appendix - selected screenshot evidence',styles['SectionQA']))
focus=json.load(open(Q/'test_cases/browser_focused.json'))['cases'];defects=json.load(open(Q/'defects/QA2_Defect_Register.json'))
choices=[(next(d['Screenshot'] for d in defects if d['Defect ID']=='QA2R-003'),'Populated Manufacturer References at 390px: measured document width 660px.',None),(next(d['Screenshot'] for d in defects if d['Defect ID']=='QA2R-004'),'Current-revision control opens an older one-node STALE snapshot.',(245,280,1000,1180)),(next(c['evidence'] for c in focus if c['id']=='UI-MOBILE-DIALOG'),'Requirement dialog at 390 x 844 fits and closes with Escape; nothing submitted.',None)]
for k,(rel,caption,box) in enumerate(choices):
 if k:story.append(PageBreak())
 p=Q/rel;im=PIL.open(p).convert('RGB');crop=im.crop(box) if box else im.crop((0,0,im.width,min(im.height,1000)))
 dest=tmp/f'preview-{k}.png';crop.save(dest);scale=min(475/crop.width,610/crop.height)
 story.append(Paragraph(caption,styles['BodyQA']));story.append(Image(str(dest),width=crop.width*scale,height=crop.height*scale,hAlign='LEFT'));story.append(Spacer(1,8));story.append(Paragraph('Labeled crop for readability; complete original capture: '+fmt(rel),styles['CaptionQA']))
def page(canvas,doc):
 canvas.setStrokeColor(colors.HexColor('#ccd9e3'));canvas.line(42,37,553,37);canvas.setFont('QA2Sans',7);canvas.setFillColor(colors.HexColor('#526577'));canvas.drawString(42,25,'PCB Architect AI | Independent QA2 | 8 Nov 2026 | Testing only');canvas.drawRightString(553,25,str(doc.page))
path=Q/'reports/PCB_Architect_AI_QA2_Report.pdf';doc=SimpleDocTemplate(str(path),pagesize=(595.28,841.89),leftMargin=54,rightMargin=54,topMargin=43,bottomMargin=51,title='PCB Architect AI - QA2 independent validation - 8 November 2026',author='Independent QA assessment');doc.build(story,onFirstPage=page,onLaterPages=page);print(path)
