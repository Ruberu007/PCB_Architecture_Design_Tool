"""Render the measured QA Markdown and actual screenshots, with no credential access."""
import json,re,html
from pathlib import Path
from reportlab.platypus import BaseDocTemplate,PageTemplate,Frame,Paragraph,Spacer,Table,TableStyle,PageBreak,NextPageTemplate,Image,KeepTogether
from reportlab.lib import colors
from reportlab.lib.styles import getSampleStyleSheet,ParagraphStyle
from reportlab.lib.pagesizes import A4,landscape
from PIL import Image as PILImage
R=Path(__file__).resolve().parents[2];Q=R/'QA';m=json.loads((Q/'reports/summary_metrics.json').read_text());env=json.loads((Q/'inventory/environment.json').read_text());md=(Q/'reports/PCB_Architect_AI_QA_Report.md').read_text();shots=json.loads((Q/'screenshots/index.json').read_text())
navy=colors.HexColor('#183248');teal=colors.HexColor('#087D89');red=colors.HexColor('#A63232');gray=colors.HexColor('#536577');light=colors.HexColor('#EDF3F7');W,H=A4;styles=getSampleStyleSheet()
styles.add(ParagraphStyle(name='BodyQA',fontName='Helvetica',fontSize=9.2,leading=13.5,spaceAfter=7,textColor=navy))
styles.add(ParagraphStyle(name='CellQA',parent=styles['BodyQA'],fontSize=7.2,leading=10,spaceAfter=0,wordWrap='CJK'))
styles.add(ParagraphStyle(name='HeadQA',parent=styles['Heading1'],fontName='Helvetica-Bold',fontSize=17,leading=21,textColor=teal,spaceBefore=15,spaceAfter=10))
styles.add(ParagraphStyle(name='SubQA',parent=styles['Heading2'],fontSize=12,leading=16,textColor=navy,spaceBefore=12,spaceAfter=7))
styles.add(ParagraphStyle(name='CoverQA',fontName='Helvetica-Bold',fontSize=32,leading=39,textColor=navy,spaceAfter=18))
styles.add(ParagraphStyle(name='KickerQA',fontName='Helvetica-Bold',fontSize=10,leading=14,textColor=teal,spaceAfter=14))
def clean(s):return s.replace('≠','!=').replace('×','x').replace('–','-').replace('—','-').replace('·','|').replace('’',"'").replace('“','"').replace('”','"').replace('→','->')
def markup(s):
 s=html.escape(clean(s));s=re.sub(r'\*\*(.+?)\*\*',r'<b>\1</b>',s);s=s.replace('`','');return s
P=lambda s,style='BodyQA':Paragraph(markup(s),styles[style])
def footer(c,doc):
 c.saveState();width,height=c._pagesize;c.setStrokeColor(teal);c.line(40,34,width-40,34);c.setFont('Helvetica',7);c.setFillColor(gray);c.drawString(40,22,'PCB Architect AI | QA assessment | 25 October 2026');c.drawRightString(width-40,22,f'Page {doc.page}');c.restoreState()
pdf=Q/'reports/PCB_Architect_AI_QA_Report.pdf';doc=BaseDocTemplate(str(pdf),pagesize=A4,leftMargin=40,rightMargin=40,topMargin=40,bottomMargin=46,title='PCB Architect AI - End-to-End QA Assessment',author='QA Engineering',pageCompression=1)
portrait=PageTemplate(id='portrait',frames=[Frame(40,46,W-80,H-86,id='normal',leftPadding=0,rightPadding=0,topPadding=0,bottomPadding=0)],onPage=footer,pagesize=A4)
LW,LH=landscape(A4);land=PageTemplate(id='landscape',frames=[Frame(40,46,LW-80,LH-86,id='wide',leftPadding=0,rightPadding=0,topPadding=0,bottomPadding=0)],onPage=footer,pagesize=landscape(A4));doc.addPageTemplates([portrait,land]);story=[]
story+=[Spacer(1,45),P('QUALITY ASSURANCE / CONTROLLED LOCAL EXECUTION','KickerQA'),P('PCB ARCHITECT AI','CoverQA'),P('Complete end-to-end QA assessment','HeadQA'),P('Actual application, bounded OpenAI probes, real Chromium screenshots and engineering controls.'),Spacer(1,16)]
banner=Table([[P('ASSESSMENT: BLOCKED','KickerQA')]],colWidths=[W-80]);banner.setStyle(TableStyle([('BACKGROUND',(0,0),(-1,-1),colors.HexColor('#FBEAEA')),('BOX',(0,0),(-1,-1),1,red),('TOPPADDING',(0,0),(-1,-1),14),('BOTTOMPADDING',(0,0),(-1,-1),8)]));story.append(banner);story+=[Spacer(1,18),P('Generation credit is exhausted. The requested real-device workflow did not reach approved components, verification, completeness or a final architecture package. No production-readiness conclusion is made.')]
summary=[['Managed QA cases','PASS / FAIL','BLOCKED / NOT RUN','Screenshots'],[str(m['total_test_cases']),f"{m['PASS']} / {m['FAIL']}",f"{m['BLOCKED']} / {m['NOT_RUN']}",str(m['screenshots_indexed'])]]
t=Table([[P(c,'CellQA') for c in row]for row in summary],colWidths=[(W-80)/4]*4);t.setStyle(TableStyle([('BACKGROUND',(0,0),(-1,0),light),('GRID',(0,0),(-1,-1),.5,colors.HexColor('#CDD9E1')),('TOPPADDING',(0,0),(-1,-1),12),('BOTTOMPADDING',(0,0),(-1,-1),12)]));story+=[t,Spacer(1,20),P('Document control','SubQA'),P('Execution date: 25 October 2026 | Asia/Colombo'),P('Commit: '+env['git_commit']+' | Branch: '+env['git_branch']),P('Regression: 183 Rust and 90 frontend tests passed. Four real OpenAI requests; generation blocked by insufficient quota. Estimated cost unknown.'),P('This report records original findings. No application source fixes were made.'),PageBreak()]
lines=md.splitlines();i=1
while i<len(lines):
 line=lines[i].strip()
 if not line:i+=1;continue
 if line.startswith('|'):
  table=[]
  while i<len(lines) and lines[i].strip().startswith('|'):
   row=[c.strip() for c in lines[i].strip().strip('|').split('|')]
   if not all(re.fullmatch(r':?-+:?',c.replace(' ',''))for c in row):table.append(row)
   i+=1
  n=max(map(len,table));table=[row+['']*(n-len(row))for row in table]
  widths=([32,190,45,W-80-267]if n==4 else [40,140,100,45,W-80-325]if n==5 else ([30,130,95,40,170,50] if table[0][0]=='ID' else [50,50,50,50,65,W-80-265])if n==6 else [50,70,W-200]if n==3 else [(W-80)/n]*n)
  if sum(widths)>W-80:widths=[w*(W-80)/sum(widths)for w in widths]
  data=[[P(c,'CellQA')for c in row]for row in table];t=Table(data,colWidths=widths,repeatRows=1,hAlign='LEFT');t.setStyle(TableStyle([('VALIGN',(0,0),(-1,-1),'TOP'),('BACKGROUND',(0,0),(-1,0),light),('ROWBACKGROUNDS',(0,1),(-1,-1),[colors.white,colors.HexColor('#F8FAFC')]),('LINEBELOW',(0,0),(-1,0),1,teal),('BOTTOMPADDING',(0,0),(-1,-1),6),('TOPPADDING',(0,0),(-1,-1),6)]));story+=[t,Spacer(1,8)];continue
 if line.startswith('## '):
  if any(x in line for x in ['OpenAI API','Milestone 1','Original defects','Screenshot appendix','Final execution']):story.append(PageBreak())
  story.append(P(line[3:],'HeadQA'))
 elif line.startswith('### '):story.append(P(line[4:],'SubQA'))
 else:story.append(P(line))
 i+=1
# Representative real screenshots; the full-resolution originals and complete index are in the handoff.
for name in ['ai-settings','power_diagram_focused','escaped_text_probe']:
 s=next((s for s in shots if s['page']==name),None)
 if not s:continue
 path=R/s['file'];im=PILImage.open(path);width,height=im.size;scale=min((LW-80)/width,(LH-150)/height)
 story+=[NextPageTemplate('landscape'),PageBreak(),P('Screenshot evidence: '+name,'SubQA'),P(f"{s['id']} | {s['route']} | {s['test_case_id']}. Original full-resolution PNG included in handoff."),Image(str(path),width=width*scale,height=height*scale),P('Preview only. QA vectors are not validated device specifications; literal script-like text is an intentional safe escaping probe.')]
doc.build(story);print(str(pdf),pdf.stat().st_size)
