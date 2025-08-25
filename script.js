// Mock data for courses and modules
const mockCourses = [
    {
        id: "course1",
        title: "Blockchain Fundamentals",
        description: "Learn the basics of blockchain technology",
        totalModules: 8,
        completedModules: 3,
        progress: 37.5,
        modules: [
            { id: "m1", title: "Introduction to Blockchain", status: "completed", description: "Understanding what blockchain is and how it works" },
            { id: "m2", title: "Cryptography Basics", status: "completed", description: "Learn about cryptographic principles" },
            { id: "m3", title: "Consensus Mechanisms", status: "completed", description: "Understanding how consensus works in blockchain" },
            { id: "m4", title: "Smart Contracts", status: "in-progress", description: "Building and deploying smart contracts" },
            { id: "m5", title: "DeFi Protocols", status: "not-started", description: "Decentralized Finance fundamentals" },
            { id: "m6", title: "NFTs and Digital Assets", status: "not-started", description: "Non-fungible tokens and digital ownership" },
            { id: "m7", title: "Blockchain Security", status: "not-started", description: "Security best practices and vulnerabilities" },
            { id: "m8", title: "Future of Blockchain", status: "not-started", description: "Emerging trends and applications" }
        ]
    },
    {
        id: "course2",
        title: "DApp Development",
        description: "Build decentralized applications from scratch",
        totalModules: 6,
        completedModules: 2,
        progress: 33.3,
        modules: [
            { id: "m1", title: "What are DApps?", status: "completed", description: "Understanding decentralized applications" },
            { id: "m2", title: "Setting Up Development Environment", status: "completed", description: "Tools and frameworks for DApp development" },
            { id: "m3", title: "Smart Contract Development", status: "in-progress", description: "Writing and testing smart contracts" },
            { id: "m4", title: "Frontend Integration", status: "not-started", description: "Connecting frontend to blockchain" },
            { id: "m5", title: "Testing and Deployment", status: "not-started", description: "Testing strategies and deployment" },
            { id: "m6", title: "Advanced DApp Features", status: "not-started", description: "Adding advanced functionality" }
        ]
    },
    {
        id: "course3",
        title: "AI and Machine Learning",
        description: "Explore artificial intelligence and machine learning concepts",
        totalModules: 10,
        completedModules: 1,
        progress: 10.0,
        modules: [
            { id: "m1", title: "Introduction to AI", status: "completed", description: "Understanding artificial intelligence" },
            { id: "m2", title: "Machine Learning Basics", status: "not-started", description: "Fundamentals of machine learning" },
            { id: "m3", title: "Neural Networks", status: "not-started", description: "Building neural networks" },
            { id: "m4", title: "Deep Learning", status: "not-started", description: "Advanced deep learning techniques" },
            { id: "m5", title: "Natural Language Processing", status: "not-started", description: "Text analysis and generation" },
            { id: "m6", title: "Computer Vision", status: "not-started", description: "Image and video analysis" },
            { id: "m7", title: "Reinforcement Learning", status: "not-started", description: "Learning through interaction" },
            { id: "m8", title: "AI Ethics", status: "not-started", description: "Ethical considerations in AI" },
            { id: "m9", title: "AI in Production", status: "not-started", description: "Deploying AI systems" },
            { id: "m10", title: "Future of AI", status: "not-started", description: "Emerging AI technologies" }
        ]
    },
    {
        id: "course4",
        title: "Web3 Development",
        description: "Master Web3 technologies and protocols",
        totalModules: 7,
        completedModules: 0,
        progress: 0.0,
        modules: [
            { id: "m1", title: "Web3 Fundamentals", status: "not-started", description: "Understanding Web3 architecture" },
            { id: "m2", title: "Ethereum Development", status: "not-started", description: "Building on Ethereum" },
            { id: "m3", title: "IPFS and Decentralized Storage", status: "not-started", description: "InterPlanetary File System" },
            { id: "m4", title: "Decentralized Identity", status: "not-started", description: "Self-sovereign identity systems" },
            { id: "m5", title: "Cross-chain Interoperability", status: "not-started", description: "Connecting different blockchains" },
            { id: "m6", title: "Web3 Security", status: "not-started", description: "Security in Web3 applications" },
            { id: "m7", title: "Web3 Tools and Frameworks", status: "not-started", description: "Development tools and libraries" }
        ]
    }
];

// Application state
let currentUser = null;
let currentCourse = null;

// DOM elements
const pages = {
    home: document.getElementById('home-page'),
    signin: document.getElementById('signin-page'),
    signup: document.getElementById('signup-page'),
    dashboard: document.getElementById('dashboard-page'),
    courseDetail: document.getElementById('course-detail-page')
};

// Navigation functions
function showPage(pageId) {
    // Hide all pages
    Object.values(pages).forEach(page => {
        if (page) page.classList.remove('active');
    });
    
    // Show target page
    if (pages[pageId]) {
        pages[pageId].classList.add('active');
    }
}

function showHome() {
    showPage('home');
    updateNavigation();
}

function showSignIn() {
    showPage('signin');
    updateNavigation();
}

function showSignUp() {
    showPage('signup');
    updateNavigation();
}

function showDashboard() {
    if (!currentUser) {
        showSignIn();
        return;
    }
    
    showPage('dashboard');
    updateNavigation();
    loadDashboard();
}

function showCourseDetail(courseId) {
    if (!currentUser) {
        showSignIn();
        return;
    }
    
    currentCourse = mockCourses.find(course => course.id === courseId);
    if (currentCourse) {
        showPage('courseDetail');
        updateNavigation();
        loadCourseDetail();
    }
}

function updateNavigation() {
    const dashboardNav = document.getElementById('dashboard-nav');
    const logoutNav = document.getElementById('logout-nav');
    
    if (currentUser) {
        dashboardNav.style.display = 'block';
        logoutNav.style.display = 'block';
    } else {
        dashboardNav.style.display = 'none';
        logoutNav.style.display = 'none';
    }
}

// Authentication functions
function signIn(email, password) {
    // Mock authentication - in real app, this would call an API
    if (email && password) {
        currentUser = {
            name: email.split('@')[0],
            email: email
        };
        
        // Store user in localStorage
        localStorage.setItem('currentUser', JSON.stringify(currentUser));
        
        showDashboard();
        return true;
    }
    return false;
}

function signUp(name, email, password) {
    // Mock registration - in real app, this would call an API
    if (name && email && password) {
        currentUser = {
            name: name,
            email: email
        };
        
        // Store user in localStorage
        localStorage.setItem('currentUser', JSON.stringify(currentUser));
        
        showDashboard();
        return true;
    }
    return false;
}

function logout() {
    currentUser = null;
    localStorage.removeItem('currentUser');
    showHome();
}

// Dashboard functions
function loadDashboard() {
    if (!currentUser) return;
    
    // Update user name
    document.getElementById('user-name').textContent = currentUser.name;
    
    // Calculate statistics
    const totalCourses = mockCourses.length;
    const completedCourses = mockCourses.filter(course => course.progress === 100).length;
    const inProgressCourses = mockCourses.filter(course => course.progress > 0 && course.progress < 100).length;
    const overallProgress = Math.round(mockCourses.reduce((sum, course) => sum + course.progress, 0) / totalCourses);
    
    // Update statistics
    document.getElementById('total-courses').textContent = totalCourses;
    document.getElementById('completed-courses').textContent = completedCourses;
    document.getElementById('in-progress').textContent = inProgressCourses;
    document.getElementById('overall-progress').textContent = overallProgress + '%';
    
    // Load courses
    loadCourses();
}

function loadCourses() {
    const coursesGrid = document.getElementById('courses-grid');
    coursesGrid.innerHTML = '';
    
    mockCourses.forEach(course => {
        const courseCard = createCourseCard(course);
        coursesGrid.appendChild(courseCard);
    });
}

function createCourseCard(course) {
    const card = document.createElement('div');
    card.className = 'course-card';
    card.onclick = () => showCourseDetail(course.id);
    
    card.innerHTML = `
        <div class="course-header">
            <h3>${course.title}</h3>
            <p>${course.description}</p>
        </div>
        <div class="course-body">
            <div class="course-progress">
                <div class="progress-bar">
                    <div class="progress-fill" style="width: ${course.progress}%"></div>
                </div>
                <p>${course.progress}% Complete</p>
            </div>
            <p><strong>${course.completedModules}</strong> of <strong>${course.totalModules}</strong> modules completed</p>
        </div>
        <div class="course-footer">
            <span class="status-badge ${course.progress === 100 ? 'completed' : course.progress > 0 ? 'in-progress' : 'not-started'}">
                ${course.progress === 100 ? 'Completed' : course.progress > 0 ? 'In Progress' : 'Not Started'}
            </span>
        </div>
    `;
    
    return card;
}

// Course detail functions
function loadCourseDetail() {
    if (!currentCourse) return;
    
    // Update course title and progress
    document.getElementById('course-title').textContent = currentCourse.title;
    document.getElementById('course-progress-fill').style.width = currentCourse.progress + '%';
    document.getElementById('course-progress-text').textContent = currentCourse.progress + '% Complete';
    
    // Load modules
    loadModules();
}

function loadModules() {
    const modulesList = document.getElementById('modules-list');
    modulesList.innerHTML = '';
    
    currentCourse.modules.forEach(module => {
        const moduleItem = createModuleItem(module);
        modulesList.appendChild(moduleItem);
    });
}

function createModuleItem(module) {
    const item = document.createElement('div');
    item.className = 'module-item';
    
    item.innerHTML = `
        <div class="module-info">
            <h3>${module.title}</h3>
            <p>${module.description}</p>
        </div>
        <div class="module-status">
            <span class="status-badge ${module.status}">
                ${module.status === 'completed' ? 'Completed' : 
                  module.status === 'in-progress' ? 'In Progress' : 'Not Started'}
            </span>
        </div>
    `;
    
    return item;
}

// Event listeners
document.addEventListener('DOMContentLoaded', function() {
    // Check if user is already logged in
    const savedUser = localStorage.getItem('currentUser');
    if (savedUser) {
        currentUser = JSON.parse(savedUser);
        updateNavigation();
    }
    
    // Form submissions
    const signinForm = document.getElementById('signin-form');
    const signupForm = document.getElementById('signup-form');
    
    if (signinForm) {
        signinForm.addEventListener('submit', function(e) {
            e.preventDefault();
            const email = document.getElementById('email').value;
            const password = document.getElementById('password').value;
            
            if (signIn(email, password)) {
                // Clear form
                signinForm.reset();
            } else {
                alert('Please enter valid credentials');
            }
        });
    }
    
    if (signupForm) {
        signupForm.addEventListener('submit', function(e) {
            e.preventDefault();
            const name = document.getElementById('signup-name').value;
            const email = document.getElementById('signup-email').value;
            const password = document.getElementById('signup-password').value;
            
            if (signUp(name, email, password)) {
                // Clear form
                signupForm.reset();
            } else {
                alert('Please fill in all fields');
            }
        });
    }
    
    // Initialize the app
    showHome();
});

// Add some interactive features
function addHoverEffects() {
    // Add hover effects to course cards
    const courseCards = document.querySelectorAll('.course-card');
    courseCards.forEach(card => {
        card.addEventListener('mouseenter', function() {
            this.style.transform = 'translateY(-5px)';
        });
        
        card.addEventListener('mouseleave', function() {
            this.style.transform = 'translateY(0)';
        });
    });
}

// Initialize hover effects when dashboard loads
document.addEventListener('DOMContentLoaded', function() {
    // Add a small delay to ensure elements are loaded
    setTimeout(addHoverEffects, 1000);
});
