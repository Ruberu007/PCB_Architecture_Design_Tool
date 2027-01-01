from pathlib import Path
import re,html,json,shutil,subprocess
from reportlab.platypus import SimpleDocTemplate,Paragraph,Spacer,Table,TableStyle
from reportlab.lib import colors
from reportlab.lib.styles import getSampleStyleSheet,ParagraphStyle
from reportlab.lib.enums import TA_LEFT
from reportlab.lib.pagesizes import A4
from pypdf import PdfReader
from PIL import Image,ImageOps,ImageDraw
root=Path('/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool/QA3_Remediation')
src=root/'PCB_Architect_AI_QA3_Remediation_Report.md';pdf=root/'PCB_Architect_AI_QA3_Remediation_Report.pdf'
styles=getSampleStyleSheet();styles.add(ParagraphStyle(name='BodyQA',fontName='Helvetica',fontSize=9,leading=11,spaceAfter=4,splitLongWords=True));styles.add(ParagraphStyle(name='CellQA',fontName='Helvetica',fontSize=7.4,leading=9.5,spaceAfter=0,splitLongWords=True));styles.add(ParagraphStyle(name='SmallQA',fontName='Helvetica',fontSize=8,leading=9.5,spaceAfter=2,splitLongWords=True))
styles['Heading1'].fontName='Helvetica-Bold';styles['Heading1'].fontSize=20;styles['Heading1'].leading=24;styles['Heading1'].textColor=colors.HexColor('#123047')
styles['Heading2'].keepWithNext=True;styles['Heading2'].fontSize=12;styles['Heading2'].leading=16;styles['Heading2'].spaceBefore=10;styles['Heading2'].textColor=colors.HexColor('#184f68')
def ascii_text(text):
 return text.replace('—','-').replace('–','-').replace('→','->').replace('↔','<->').replace('’',"'").replace('…','...').encode('ascii','replace').decode()
def inline(s):
 s=html.escape(ascii_text(s));return re.sub(r'`([^`]+)`',r'<font name="Courier">\1</font>',s)
lines=src.read_text().splitlines();story=[];i=0
while i<len(lines):
 line=lines[i]
 if not line.strip():i+=1;continue
 if line.startswith('|'):
  rows=[]
  while i<len(lines) and lines[i].startswith('|'):
   cells=[x.strip() for x in lines[i].strip('|').split('|')]
   if not all(re.match(r'^[-: ]+$',x) for x in cells):rows.append([Paragraph(inline(x),styles['CellQA']) for x in cells])
   i+=1
  widths=[80,260,171] if len(rows[0])==3 else [155,356]
  t=Table(rows,colWidths=widths,repeatRows=1,hAlign='LEFT');t.setStyle(TableStyle([('BACKGROUND',(0,0),(-1,0),colors.HexColor('#e6eff4')),('VALIGN',(0,0),(-1,-1),'TOP'),('GRID',(0,0),(-1,-1),0.35,colors.HexColor('#c5d1da')),('LEFTPADDING',(0,0),(-1,-1),5),('RIGHTPADDING',(0,0),(-1,-1),5),('TOPPADDING',(0,0),(-1,-1),5),('BOTTOMPADDING',(0,0),(-1,-1),5)]));story.extend([t,Spacer(1,8)]);continue
 if line.startswith('# '):story.append(Paragraph(inline(line[2:]),styles['Heading1']))
 elif line.startswith('## '):story.append(Paragraph(inline(line[3:]),styles['Heading2']))
 elif line.startswith('- '):story.append(Paragraph('&#8226; '+inline(line[2:]),styles['SmallQA']))
 else:story.append(Paragraph(inline(line),styles['BodyQA']))
 i+=1
def page(canvas,doc):
 canvas.saveState();canvas.setFont('Helvetica',8);canvas.setFillColor(colors.HexColor('#587082'));canvas.drawString(42,A4[1]-24,'PCB ARCHITECT AI | QA3 remediation');canvas.setFont('Helvetica',7);canvas.drawString(42,22,'Independent QA4 handoff - architecture/software validation only');canvas.drawRightString(A4[0]-42,22,f'Page {doc.page}');canvas.restoreState()
SimpleDocTemplate(str(pdf),pagesize=A4,rightMargin=42,leftMargin=42,topMargin=42,bottomMargin=38,title='PCB Architect AI - QA3 Remediation Report',author='Engineering remediation').build(story,onFirstPage=page,onLaterPages=page)
reader=PdfReader(str(pdf));text='\n'.join(p.extract_text() or '' for p in reader.pages);assert '206 passed' in text and '97 passed' in text
render=Path('/private/tmp/qa3-report-render');render.mkdir(exist_ok=True)
import pypdfium2 as pdfium
p=pdfium.PdfDocument(str(pdf));images=[]
for n in range(len(p)):
 image=p[n].render(scale=1.3).to_pil().convert('RGB');image.save(render/f'page-{n+1}.png');images.append(image)
for start in range(0,len(images),4):
 sheet=Image.new('RGB',(1200,1740),'#dfe6eb')
 for index,img in enumerate(images[start:start+4]):
  thumb=ImageOps.contain(img,(580,820));x=(index%2)*600+10;y=(index//2)*870+22;sheet.paste(thumb,(x,y));ImageDraw.Draw(sheet).text((x,y-16),f'Page {start+index+1}',fill='black')
 sheet.save(root/'regression'/f'report_preview_{start//4+1}.png')
import pdfplumber
bad=[]
with pdfplumber.open(pdf) as d:
 for page_no,page_obj in enumerate(d.pages,1):
  for word in page_obj.extract_words():
   if word['x0']<29 or word['x1']>page_obj.width-29 or word['top']<12 or word['bottom']>page_obj.height-12:bad.append({'page':page_no,'word':word['text']})
assert not bad,bad
(root/'regression/pdf_validation.json').write_text(json.dumps({'status':'PASS','pages':len(reader.pages),'text_bounds_violations':bad,'rendered_pages':len(images),'preview_files':[f'regression/report_preview_{i+1}.png' for i in range((len(images)+3)//4)]},indent=2));print('Report PDF created and rendered:',len(reader.pages),'pages')
